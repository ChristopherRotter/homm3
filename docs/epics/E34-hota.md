# E34 — HotA's content

Status: **refined** (2026-11-30, M0, with the user, HTA-Q1). **M1 closed** 2026-11-30 at its
checkpoint (HTA-Q2); **M2 refined**, M3 to M7 sketched in their order (decision 8). E18 is done
(2026-12-01). M2 is being built: T2a, the readers, ran ahead of the base game (decision 10; done
2026-12-05), T2b to T2e since 2026-12-29 (decision 11). Each domain part is built by the lane that
owns it (decision 4), the `hota` pack by the hota lane (decision 9). It builds on E18, which makes
HotA and WoG playable together (decision 3).

## Goal

Horn of the Abyss (HotA Crew; version **1.8.1**, the user's installation) as an edition of the
engine, truthful to HotA as the engine is to SoD. It covers HotA's factions, creatures, heroes,
artifacts, spells, skills, objects, map format and rule changes, plus HD's features that depend on
HotA's content (E29 decision 7). A SoD game stays exactly as it is.

## Decisions

The user, 2026-11-30 (M0, HTA-Q1):

1. **Every source may be read, and HotA's main archive is decrypted locally.** The sources are:
   - HotA's plain data (`HotA.dat`, `HotA_lng.lod`'s text tables);
   - observation of HotA under Wine;
   - the wiki's HotA sections and VCMI's HotA support where it exists;
   - `HotA.dll`'s code, read under the same rules as `Heroes3.exe` and HD's DLLs
     (`docs/exe/README.md`; E29 decision 5). Addresses, our names, record layouts and findings in
     our own words are committed. HotA's binaries, a listing and decompiled code never are.

   `HotA.lod` is encrypted. It is decrypted from the user's own installation: into `original-data/`
   *(T1a: only its directory is obfuscated, names hashed and numbers xored with a key in its own
   header; the data are plain zlib, so "decrypted" means decoded)*
   for the harvest, and by the clients at run time to draw HotA's art. It is never written back and
   never committed. HotA's art, sounds and flavour text are never committed. Harvested gameplay
   numbers and names go into a `hota` pack, as Q13 allows for SoD's. The installation stays
   read-only (AGENTS.md).
2. **HotA is its own edition.** A `hota` pack depends on `sod`. A game that enables it plays HotA
   1.8.1's rules whole: its new content, its changes to SoD's content (as the pack's overrides) and
   its changed rules (as that edition's rules, in the shape E11's ADR gives an edition). A game
   without it plays SoD unchanged. HotA is pinned to 1.8.1, and a later HotA release is later
   work.
3. **E18 makes HotA and WoG playable together in one game** *(corrected at T1d, HTA-Q2: the
   user's choice, over "the extension shape only" (recommended) and "the shape now, the
   combination later")*. E18 is the extension shape (what an extension may add: content, counts,
   new primitives; and change: rules, through ADR-0006's compiled rule modules) **and** the
   combined game: a game may enable `hota`, `wog` or both, and with both it plays WoG's features
   on HotA's content. HotA alone stays its own edition, truthful to plain HotA (decision 2), and
   WoG alone to ERA 2.304 (E35 decision 8). The combination has no original to compare with.
   *(Settled at E18's refinement, 2026-12-01, Q60; ADR-0031:)* WoG's features are **absent** on
   HotA's content at first (E18 decision 1; authored rows may fill the gaps in E35's increment
   14); the packs are ranked at setup; a rule both change is one switch with a variant per
   edition or extension (SoD, HotA, ERA), its toggles game options chosen at setup (E18
   decision 2). HotA's requirements were the survey's §6.
4. **The survey comes now, the building after the base game.** M1 (reading, survey, harness) runs
   now in a new lane `hota`, beside the others. The building starts once the base game's epics are
   done (E09, E10, E12, E14, E31; the clients' E24 and E27). Each domain part is then built by its
   owning lane from its inbox (battle, adventure, town, rmg, ai, the clients). The hota lane keeps
   the epic, the survey, the reading of `HotA.dll` and the coordination, and harvests the `hota`
   pack (decision 9).
5. **HD's features that depend on HotA's content are E34's** (E29 decision 7). They are built with
   the HotA content they depend on.

The user, 2026-11-30 (M1's checkpoint, HTA-Q2), besides decision 3's correction:

6. **The reference is plain HotA** (`h3hota.exe`, without HD) under Wine, as the original is
   SoD's (confirmed). HD under HotA is not a reference (E29 decision 2).
7. **Not built** (confirmed): HotA's online lobby and ranked play (the project has its own
   server, E16, E21 and E28), its map, campaign and template editors, and its online-only rules
   (the 100-round battle limit of online templates, the gosolo command).
8. **The building is cut by layer** (recommended, confirmed): M2 the pack, then the maps (M3),
   the rules (M4), the clients (M5), the computer player (M6) and the generator (M7), each lane
   building its part from its inbox, in parallel once M2's pack is in.
9. **The hota lane harvests the `hota` pack** (recommended): it owns `packs/hota/` and a `hota`
   module of `h3-harvest` (the battle lane's crate; the user's consent to that cross-lane path),
   the readers of `HotA.dat` and `HotA.lod` ported there from its tools. `lanes.toml` changes at
   M2's T2a, in a `shared/` pull request. The domain lanes consume the pack.

The user, 2026-12-04 (HTA-Q3):

10. **M2's T2a runs now, ahead of decision 4's wait** (recommended), split at a seam: T2a1 the
    lane's paths and both containers read in Rust, checked against the tools; T2a2 the names of
    `HotA.lod`'s entries and T2a's full acceptance. T2b to T2e still wait for the base game's
    epics; over the whole of T2a in one session, and catch-up edits only.

The user, 2026-12-29 (HTA-Q4):

11. **Decision 4's wait is over for M2** (recommended): T2b to T2e run now, in order, one pull
    request each. E09, E10, E12, E14, E27 and E31 are done; E24's last task (the map client) still
    runs and touches none of the pack's files. M3 to M7 start as decision 8 has them, once M2's
    pack is in.
12. **M2's pull requests may change other lanes' paths, `cross-lane`:** the packaging's lists, tests
    that load the pack, `h3-harvest`'s helpers made visible to the `hota` module, **and small engine
    fixes** where a domain crate's bound or fixed size refuses HotA's data (E18's counts audit), as
    long as every SoD hash stays (the user's choice over the first three only (recommended)).

## What is known (the refinement, 2026-11-30)

The installation is `D:\Heroes3\HoMM 3 HotA` (read-only). `HotA_Setup.ini` gives "Main
Version=1.8.1". It also holds HD 5.8.0 (E29).

- **Code:** `HotA.dll` is 2 589 696 bytes (dated 2026-11-30). It patches **`h3hota.exe`** at load
  (2 932 736 bytes: the game in SoD 3.2's layout, H3API's, with a stub that loads the DLL; T1a),
  not the GOG `Heroes3.exe` the repo's map describes. `h3hota HD.exe` is HD's. Also present: `hota_me.dll`, `HotA_Update.dll`, `HotA_launcher.exe`, the
  editors `h3hota_maped.exe`, `h3hota_cmped.exe` and `h3hota_tmpled.exe`, and
  `HotA_Data/hota_te.dll` (Qt-based). HD keeps its own patched copies of `HotA.dll`, `HotA.dat` and
  `hota_me.dll` (`_HD3_Data/*_181fix`).
- **Data:**
  - `HotA.dat` (394 985 bytes) is an unencrypted container with the magic `HDAT`, version 2 and
    0x1B1 entries, starting with `monst150` → `Monsters\monster150.str`: records in the game's own
    layouts (creatures, heroes, classes, a town) and text tables (T1a).
  - `Data/HotA_lng.lod` is a standard LOD of 225 entries: 60 text tables (`CRTRAITS.TXT`,
    `HCTRAITS.TXT`, `HeroSpec.txt`, `CrBanks.txt`, `artraits.txt`, `BldgSpec.txt`, `GENRLTXT.TXT`,
    …), 92 DEFs, 22 PCXs, 40 MSKs and 11 `.h3c`.
  - `Data/HotA.lod` has 5 232 entries. Its data are plain zlib; only its directory is obfuscated
    (names hashed, numbers xored with a key in its header; T1a). `HotA_ext.lod` and `HotA_l_ext.lod` are empty
    (0 entries). There are also `HotA.snd`, `HotA_lng.snd` and `HotA.vid`.
- **Maps:** 69 of the 243 maps in `Maps/` are HotA's format: format 0x20 (SoD's is 0x1C) and
  sub-version 10. There are 35 HotA generator templates in `HotA_RMGTemplates/*.h3t` (tab-separated
  text). `random_maps/` holds 29 files the user's earlier HotA generated (26 of sub-version 6).
- **Settings:** `HotA_Settings.ini` (the game's options) and `HotA_Setup.ini` (the version).

## Closed milestones

Scope, tasks and exit verbatim in `E34-archive.md`; each task's record in `E34-log.md`.

| Milestone | Closed | What it gave |
|---|---|---|
| M1 — The reading, the survey and the reference | 2026-11-30 (HTA-Q2) | the installation and `HotA.dll`'s patch map, the survey (72 items, E18's requirements), the harness under HotA, the decoder; decisions 6 to 9 |

## M2 — The `hota` pack (refined)

Refined 2026-11-30 at M1's checkpoint (HTA-Q2). E18 is done (2026-12-01, ADR-0031): its shape
is in. **T2a done** 2026-12-05 (decision 10), **T2b done** 2026-12-29 (decision 11), T2c, T2d and T2e done: M2's exit holds, its checkpoint with the user is next.

Scope: HotA 1.8.1's gameplay data, harvested by the hota lane (decision 9) from the user's
installation into `packs/hota/`, a pack on `sod` (decision 2): the new content (the survey's D
items of §1 and the data parts of its P items), the overrides of SoD's content (§2's D items) and
the edition switched on (each R item's switch set to HotA's value, in E18's shape). No rule is
built here (M4) and no map read (M3). Nothing of HotA's is committed but numbers and names
(decision 1); the readers' tests use synthetic archives.

- **T2a — The readers and the lane's paths** (done 2026-12-05). `lanes.toml` gives the hota lane `packs/hota/` and
  `h3-harvest`'s `hota` module (a `shared/` pull request, `cross-lane`). `HotA.dat`'s container
  (`hota_dat.py`) and the hashed LOD (`hota_lod.py`, names by hashing candidates) ported into
  that module, tested on synthetic archives. Acceptance: on the user's installation (with
  original data) the Rust readers list what the tools list, entry for entry. Split (decision 10):
  - **T2a1 — done** 2026-12-04 (`E34-log.md`, `## M2 T2a1`): the paths; `h3_harvest::hota`'s
    `dat` and `lod` readers; `check_installation` in `verify --with-original-data`;
    `examples/hota_list.rs` equal to both tools on 1.8.1 (columns 1 to 5 of `hota_lod.py`).
  - **T2a2 — done** 2026-12-05 (`E34-log.md`, `## M2 T2a2`): `h3_harvest::hota::names` names
    the entries in the tool's four rounds; `hota_list lod` equals `hota_lod.py list` whole on
    1.8.1 (4 180 named), `hota_list decode` its `decode` byte for byte, and the plain LOD reads
    in `h3_formats::lod` as the hashed one; `check_installation` names when the lists are staged.
- **T2b — The pack's frame** (done 2026-12-29, `E34-log.md`, `## M2 T2b`). `packs/hota/` on `sod`:
  the edition pinned by its files' hashes, `core.toml` (HotA's terrains and factions) and
  `numbers.toml` (the content's original numbers under format 0x20, ADR-0031 point 9) harvested and
  checked, `adventure.toml` (since T2c3a a hand-written part and a harvested one); a game with `hota` loads and
  plays. The counts follow the content (T2c). **HotA's options and switches come with their rules**
  (M4): no context has a switch yet, a `[[switch]]` row of an unknown one is an error, and an option
  no rule reads would lie; T2e hands the lanes the list.
- **T2c — The new content.** Creatures 150 to 199 (HT-6, `HotA.dat`'s records), classes and heroes
  (HT-10, HT-43), the three towns (HT-1, HT-4, HT-5), artifacts (HT-13), the skill and spell
  counts (HT-19), banks, warehouses and objects (HT-20 to HT-22, HT-25), terrains and battlefields
  (HT-27, HT-29), map sizes (HT-31); the P items' data parts with them. The Cannon (L1) a
  `[[war_machine]]` row of the pack's `battle.toml` (`creature`, `position`; pack format v54;
  the battle lane's E18 note). Each table with its source label and a check against the
  installation. Split by content:
  - **T2c1 — done** 2026-12-29 (`E34-log.md`, `## M2 T2c1`): creatures 150 to 199, skills 28 and
    29, spell 81, classes 18 to 23, heroes 156 to 214, artifacts 141 to 165 (HT-6, HT-10, HT-13,
    HT-19; the data of HT-7, HT-8, HT-11, HT-14 to HT-17), what the engine has no term for named in
    the pack (HTA-STUB-1 to -5).
  - **T2c2 — done** 2026-12-29 (`E34-log.md`, `## M2 T2c2`): the three towns (HT-1 to HT-3, HT-5;
    trees, costs, hordes, guilds, names, Taverns, puzzles, sieges with Bulwark's stronger walls),
    Conflux's Vault of Ashes (HT-4); what eight buildings do is named in the pack (HTA-STUB-6),
    the Electric Tower's use is M4's.
  - **T2c3 — The map's content** (HT-9, HT-20 to HT-22, HT-25, HT-29, HT-31), split:
    - **T2c3a — done** 2026-12-29 (`E34-log.md`, `## M2 T2c3a`): 27 dwellings (HT-9, HT-25), the 12
      banks (HT-20), the 7 warehouses (HT-21), the towns' random dwellings, the classes' aggression;
      what is left out is HTA-STUB-7.
    - **T2c3b — done** 2026-12-29 (`E34-log.md`, `## M2 T2c3b`): the three special battlefields with
      their grounds and 47 of the 60 obstacles (HT-29; thirteen are placed by no battle's start; the
      draw's own order is HTA-STUB-8).
    - **T2c3c — done** 2026-12-29 (`E34-log.md`, `## M2 T2c3c`): 29 other objects, ten in the
      game's terms and nineteen named (HTA-STUB-9), the monoliths' channels to 11 and 24, the largest
      map 252 (HT-22, HT-25, HT-31; the data of HT-23).
- **T2d — SoD's content changed** (done 2026-12-29)**.** The overrides from `HotA_lng.lod`'s 35 changed tables and
  `HotA.dat`: creatures' numbers (HT-35), spells' numbers (HT-37), artifacts (HT-41), starting
  armies (HT-42), banks (HT-45), renames (HT-48), fight and AI values (HT-50). Split by what the
  pack format has:
  - **T2d1 — done** 2026-12-29 (`E34-log.md`, `## M2 T2d1`): 27 creatures (HT-35, HT-50, the data of
    HT-36); two abilities without a term are HTA-STUB-10.
  - **T2d2 — done** 2026-12-29 (`E34-log.md`, `## M2 T2d2`): pack format v57's overrides (#1871); 8
    spells (HT-37), 147 heroes' armies (HT-42), ten classes' weights, four artifacts (HT-41); what
    three spells do beyond their numbers is HTA-STUB-11.
  - **T2d3 — done** 2026-12-29 (`E34-log.md`, `## M2 T2d3`): the parts' overrides; seven towns' costs and
    requirements (HT-46's data), two banks (HT-45), dwelling names (HT-48), the Stables.
- **T2e — The edition switched on, the inboxes filled** (done 2026-12-29, `E34-log.md`, `## M2 T2e`; no
  switch exists yet, so the pack lists the 21 rules, HTA-STUB-12)**.** The pack sets each R item's switch to
  HotA's value (E18's shape), HotA's column of E35's switch table confirmed or corrected
  (`docs/rules/surveys/E35-wog.md` §5.2; the survey's HT-42, -47, -52, -54, -60, -61, -62); the items of M3 to M7 go to their lanes' inboxes (battle, adventure,
  town, rmg, ai, client, map-client) with the survey's ids. Acceptance: M2's exit holds.

Exit: a game with `hota` loads HotA's content and overrides and names HotA's rules as switched on
(each to be built in M4); SoD's games unchanged (replays and hashes); every harvested value traced
to its source; M3 to M7 in the owning lanes' inboxes.

## M3 to M7 — Sketched

Each starts once M2's pack is in (decision 8), built by its lanes in parallel.

- **M3 — HotA's maps:** the 0x20 format read by `h3_map` and the 69 shipped HotA maps imported (a
  census, as E08 did for SoD's).
- **M4 — The rules:** the battle, adventure, town and hero differences, each built by its lane
  from its inbox, with rule ids, sources and tests.
- **M5 — The clients:** HotA's art from the decrypted archive at run time, its new screens, and HD's
  features that depend on HotA's content (decision 5); checked against plain HotA under Wine.
- **M6 — The computer player:** HotA's changes to the original's computer player (E31's port), by
  the ai lane.
- **M7 — The generator:** HotA's generator and `.h3t` templates on E14's `h3-rmg`, by the rmg lane.

## Later (other epics)

- E18: the extension shape and HotA and WoG played together (decision 3); HotA's requirements in
  the survey's §6.
- E11: the edition as pack data, whose shape decision 2 reuses.
