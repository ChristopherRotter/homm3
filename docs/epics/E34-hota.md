# E34 — HotA's content

Status: **M1 and M2 closed** (2026-11-30, HTA-Q2; 2026-12-29, HTA-Q5): the `hota` pack is in. **M3 to M7
released** (decision 13), a batch per lane in two waves. Each domain part is built by the lane that owns
it (decision 4). It builds on E18, which makes HotA and WoG playable together (decision 3).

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

The user, 2026-12-29 (HTA-Q5, M2's checkpoint): "Release milestones such that lanes can build as much as
possible in one batch."

13. **M3 to M7 are released at once**, cut by what waits for what instead of one after the other
    (decision 8's layers stay the milestones): the batches below. So that they run side by side, by the
    pull request that carries this decision (the user's merge is the consent):
    - the adventure lane builds its two batches on **two temporary sub-lanes** beside E33;
    - `packs/hota/`, its gap-fill file, the survey and the batches' logs are **common paths**;
    - a batch's pull request may be **`cross-lane`** as decision 12 allows, and for what a new command or event
      needs to compile (`h3-protocol`'s mapping, `h3-sim`'s encodings with their version steps);
    - **one checkpoint with the user per batch**, not per increment.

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
| M2 — The `hota` pack | 2026-12-29 (HTA-Q5) | `packs/hota/`: HotA 1.8.1's new content and its changes to SoD's, harvested and checked against the installation; the rules it changes listed; decisions 10 to 12 |

## M3 to M7 — Released (decision 13)

All five are released, cut by lane into **one batch each** in two waves. A batch is a list in its order;
its lane works it off without a checkpoint in between: what needs the user goes to `docs/OPEN-QUESTIONS.md`,
the item is parked and the next one taken (but for `AGENTS.md`'s "When to stop and ask"); one checkpoint with
the user closes the batch. Items `HT-<n>`: the survey's §6; what is known of each: its §1 to §3.

| Batch | Milestone | Lane | Waits for |
|---|---|---|---|
| **H** | M4's shared piece, then the closure | hota | – |
| **B** | M4 in battle | battle | – (its last item: H1) |
| **A1** | M3, the maps | adventure, sub-lane 1 (`docs/lanes/adventure/sub1/`) | – |
| **A2** | M4 on the map | adventure, sub-lane 2 (`docs/lanes/adventure/sub2/`) | – (its last items: B7's field, H1) |
| **T** | M4 in towns | town | – (its last item: B6) |
| **R** | M7, the generator | rmg | – (its last item: A1.3) |
| **C** | M5, the art and the battle | client | – (its last item: B2) |
| **MC** | M5, the map and the towns | map-client | C1, A1.2; its ships A2.5 |
| **AI** | M6, the computer player | ai | B, T, A2 |

**Wave 1** is H, B, A1, A2, T, R and C, side by side; **wave 2** MC and AI, each whole in one go. **Merge early
what others wait for:** H1, A1.2, A1.3, A2.5, B2, B6, B7, C1: each its own pull request as soon as it is done.

### Wave 1

**H — hota**
- **H1 — The skills' numbers.** The pack format cannot change a skill of a pack below: a
  `[[secondary_skill_override]]` (a `shared/` pull request), then the sixteen skills' numbers read in
  `HotA.dll` and harvested (HT-40's data). B8 and A2.7 build what is more than a number.
- **H2 — The closure**, when the batches are in: every survey item and `HTA-STUB` audited, the pack in the
  packages (`packaging/archive_files.py` leaves it out), HotA's maps in `crates/h3-server/shipped-maps.toml`.

**B — battle**
- **B1 — The switches' registry**, with luck and the Shackles of War (HT-52, HT-54: read, survey §3).
- **B2 — The other changed rules** (leads, read first): shooters in a melee (HT-51; C and the wire need its
  command), the Arrow Tower and Accurate Shot (HT-53), the hit-and-run ban and the Cyclopes (HT-54), machines
  protected by their skills (HT-55).
- **B3 — Spells and SoD's creatures:** HT-38 with HTA-STUB-11, HT-36 (HTA-STUB-10), Freezing (HT-15).
- **B4 — The Cannon at walls** (HT-8, HTA-STUB-2), the Electric Tower (HT-3).
- **B5 — The new creatures' abilities**, about 24 kinds (HT-7, HTA-STUB-1): the largest item, a pull request
  per group.
- **B6 — Artifacts** (HT-14, HTA-STUB-4), **Interference and Runes** (HT-16, HT-17, HTA-STUB-3): how many runes
  a side brings is part of the battle's setup, which T5 fills.
- **B7 — The fields:** the obstacles' own draw (HT-29, HTA-STUB-8), guards in named places (HTA-STUB-7), battles
  on ships (HT-30), which A2.5 starts.
- **B8 — The skills in battle** (HT-40, HT-44), after H1: Ballistics (`ballist.txt`: at Expert every shot at a
  wall hits), Artillery, First Aid, Armorer, Sorcery, Resistance, Eagle Eye, Tactics.

**A1 — adventure, sub-lane 1: the maps** (`h3-map`, the event system's run)
- **A1.1 — Format 0x20** with sub-version 10 read from `HotA.dll`'s loader into `docs/formats/h3m.md` and
  `h3_map` (HT-65; VCMI reads to sub-version 3 only): the 69 shipped maps to their last byte.
- **A1.2 — The import:** `packs/hota/numbers.toml`, the towns' `TownFormat` row (12 factions, 215 heroes, the
  building slots and whether 0x20 renumbers them, the event's and the random stacks' layouts), the new
  objects' bodies, the Quest Gate, Sea Portals (ADV-QUIRK-44), maps past 144 (HT-31; CT-36, CT-114, CT-115,
  `limits.rs`). The census: 69 of 69 import, what has no rule yet named.
- **A1.3 — The writer** in 0x20, for R4 and staged experiments.
- **A1.4 — The event system** (HT-32), its data and its run.
- The campaigns (HT-33) wait for E20.

**A2 — adventure, sub-lane 2: the rules on the map** (`h3-adventure`, `h3-game`, `h3-heroes`)
- **A2.1 — The switches' registry**, with the starting armies and the map dwellings (HT-42, HT-60: read). The
  armies' switch is `adventure.starting_army`: `h3-game` has no ruleset part, and the chances are the
  adventure part's `starting_stack_chances` (E35's table has `game.`, which is no switch context).
- **A2.2 — Movement and guards** (HT-56, HT-57, HT-39).
- **A2.3 — Months, taverns, offered skills, SoD's objects** (HT-34, HT-58, HT-59, HT-47).
- **A2.4 — The new objects' visits** (HT-22, HT-23; HTA-STUB-9 but for the vehicles), the Churchyard
  (HTA-STUB-7), the Kobolds (HTA-STUB-1).
- **A2.5 — Ships and the Airship** (HT-24; E18's L7: a record per vehicle), Taverns and Prisons on water (HT-26),
  a battle on ships started (after B7).
- **A2.6 — The setup:** the default bans and the heroes offered (HT-12, HT-64; `E34-log.md`, `## M2 T2d2`),
  Frederick (HT-11, HTA-STUB-5).
- **A2.7 — The skills on the map** (HT-40, HT-44), after H1: Logistics, Pathfinding, Scouting, Mysticism,
  Estates, Learning, Intelligence, Necromancy.

**T — town**
- **T1 — The switches' registry**, with the starting dwellings (HT-61: read; the draw's number is
  `level_2_dwelling_chance`).
- **T2 — Which dwelling is meant:** `TWN-STUB-28` and `-29` (Factory's two level 7 lines, Cove's third step, in
  the garrison week, a map's random garrison and the neutral garrison), Factory's Gantries (HTA-STUB-7).
- **T3 — Buildings:** SoD's changed ones (HT-46), the new towns' own as roles (HT-2, HTA-STUB-6, CT-84).
- **T4 — Spell research** (HT-18).
- **T5 — The two Runes buildings of Bulwark**, after B6.

**R — rmg**
- **R1 — The reading:** 129 functions of the area `generator` against E14's steps; the phase oracle under HotA
  (`clients/capture/h3rmg.py`, `hota-setup.sh`).
- **R2 — Its data:** the 35 `.h3t` templates, `rmg.txt`, `rand_trn.txt`, `rmgobjects0` and `rmgobjects1`,
  `objects.txt`, harvested by a file of its own (`crates/h3-harvest/src/hota/rmg.rs`) into `packs/hota/rmg.toml`.
- **R3 — The generator** beside `sod` and `custom`, sizes to 252 (HT-62, HT-66).
- **R4 — Maps written, compared with HotA's and played**, after A1.3.

**C — client**
- **C1 — The decoders** in `h3-assets` (HT-67; common, map-client waits for them): `HotA.lod`'s hashed
  directory, `P32F` pictures, `D32F` DEFs, the DEFs whose frame size counts the header.
- **C2 — The edition:** the clients' packs are fixed to three (`PACKS` in `h3-battle-client` and
  `h3-map-client`'s `creature.rs`); a new game chooses HotA, its files found in the user's installation.
- **C3 — The battle:** creatures, battlefields, the new sieges, bad luck (HT-68's battle half).
- **C4 — The menu, the loading screen, the texts** (HT-71, HT-49).
- **C5 — The shooters' melee button** (HT-70), after B2. HD's features (HT-72) stay with E29.

### Wave 2

**MC — map-client**, after C1 and A1.2, best when E24 has closed
- **MC1 — The three towns' screens** (HT-68's town half; the drawing order also changed for Castle, Inferno and
  Conflux: survey §2, "Read at M2 T2d1").
- **MC2 — The map:** two terrains, the new objects and dwellings, the minimap to 252, the ambient sounds (HT-69).
- **MC3 — Ships and the Airship**, after A2.5.
- **MC4 — The quest log and the keys** (HT-70's map half), the visits' dialogs.

**AI — ai**, after B, T and A2
- **M6 whole** (HT-63): the 144 functions of the area `ai` on E31's port; the new content's valuation, the loops'
  fixes, the estimates under HotA's rules. The values are in the pack (HT-50).

### Working side by side

- **A rule built:** its `[[switch]]` row, variant `hota`, comes into the pack and its row leaves
  `[[rule_change]]` (or `[[unbuilt]]`) in `crates/h3-harvest/src/hota/gapfill.toml`; then the pack is
  regenerated. On a merge conflict in `packs/hota/` regenerate, never merge by hand.
- **Common paths** since decision 13 (`lanes.toml`): `packs/hota/`, `gapfill.toml`, the survey `E34-hota.md`, a log
  per batch (`docs/epics/E34-log-<batch>.md`). `docs/exe/hota-map.toml` only the hota lane writes anew.
- **Needed on every machine:** HotA's staging set (`docs/rules/surveys/E34-installation.md` §7), the traps of
  reading `HotA.dll` (`docs/lanes/hota/TRAPS.md`).
- **SoD's hashes and replays stay** in every pull request of every batch.
- **The wog lane builds on the same switches:** ERA's variants (`E35-wog.md` §5.2) come beside HotA's later.

## Later (other epics)

- E18: the extension shape and HotA and WoG played together (decision 3); HotA's requirements in
  the survey's §6.
- E11: the edition as pack data, whose shape decision 2 reuses.
