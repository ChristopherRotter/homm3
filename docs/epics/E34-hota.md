# E34 — HotA's content

Status: **refined** (2026-11-30, M0, with the user, HTA-Q1). M1 is refined and M2 to M7 are
sketched. M1 starts now in the new **hota** lane. The building (M2 onward) waits until the base
game's epics are done, and each domain part is built by the lane that owns it (decision 4). It
builds on E18's extension shape (decision 3).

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
   for the harvest, and by the clients at run time to draw HotA's art. It is never written back and
   never committed. HotA's art, sounds and flavour text are never committed. Harvested gameplay
   numbers and names go into a `hota` pack, as Q13 allows for SoD's. The installation stays
   read-only (AGENTS.md).
2. **HotA is its own edition.** A `hota` pack depends on `sod`. A game that enables it plays HotA
   1.8.1's rules whole: its new content, its changes to SoD's content (as the pack's overrides) and
   its changed rules (as that edition's rules, in the shape E11's ADR gives an edition). A game
   without it plays SoD unchanged. HotA is pinned to 1.8.1, and a later HotA release is later
   work.
3. **E18 becomes the epic that makes the engine able to hold HotA and WoG.** E18 is the extension
   shape: what an extension may add (content, counts, new primitives) and change (rules, through
   ADR-0006's compiled rule modules), designed for both. E34's survey writes HotA's requirements
   for it (M1 T1d). WoG's requirements are E18's own work. E34 builds on that shape, so E18 is
   refined and its shape decided before E34's M2. *(The session's reading of the answer "E18
   becomes the epic for making HotA and WoG compatible"; correct it at M1's checkpoint if meant
   otherwise.)*
4. **The survey comes now, the building after the base game.** M1 (reading, survey, harness) runs
   now in a new lane `hota`, beside the others. The building starts once the base game's epics are
   done (E09, E10, E12, E14, E31; the clients' E24 and E27). Each domain part is then built by its
   owning lane from its inbox (battle, adventure, town, rmg, ai, the clients). The hota lane keeps
   the epic, the survey, the reading of `HotA.dll` and the coordination. Who harvests the `hota`
   pack (the `h3-harvest` tool is the battle lane's) is settled at M2's refinement.
5. **HD's features that depend on HotA's content are E34's** (E29 decision 7). They are built with
   the HotA content they depend on.

**The session's proposals, to confirm at M1's checkpoint:**
- **The reference** is plain HotA (`h3hota.exe`, without HD) under Wine, as the original is SoD's.
  HD under HotA is not a reference (E29 decision 2).
- **Not built:** HotA's online lobby (the project has its own server, E16, E21 and E28), and HotA's
  editors (map, campaign and template editors).

## What is known (the refinement, 2026-11-30)

The installation is `D:\Heroes3\HoMM 3 HotA` (read-only). `HotA_Setup.ini` gives "Main
Version=1.8.1". It also holds HD 5.8.0 (E29).

- **Code:** `HotA.dll` is 2 589 696 bytes (dated 2026-11-30) and patches SoD's `Heroes3.exe` (the
  Complete's 2 732 032-byte build) at load. `h3hota.exe` is the plain loader (2 932 736 bytes) and
  `h3hota HD.exe` HD's. Also present: `hota_me.dll`, `HotA_Update.dll`, `HotA_launcher.exe`, the
  editors `h3hota_maped.exe`, `h3hota_cmped.exe` and `h3hota_tmpled.exe`, and
  `HotA_Data/hota_te.dll` (Qt-based). HD keeps its own patched copies of `HotA.dll`, `HotA.dat` and
  `hota_me.dll` (`_HD3_Data/*_181fix`).
- **Data:**
  - `HotA.dat` (394 985 bytes) is an unencrypted container with the magic `HDAT`, version 2 and
    0x1B1 entries, starting with `monst150` → `Monsters\monster150.str`. It looks like object and
    creature definitions; T1a reads its layout.
  - `Data/HotA_lng.lod` is a standard LOD of 225 entries: 60 text tables (`CRTRAITS.TXT`,
    `HCTRAITS.TXT`, `HeroSpec.txt`, `CrBanks.txt`, `artraits.txt`, `BldgSpec.txt`, `GENRLTXT.TXT`,
    …), 92 DEFs, 22 PCXs, 40 MSKs and 11 `.h3c`.
  - `Data/HotA.lod` has 5 232 entries and is **encrypted**: the directory's names are scrambled and
    the payload's entropy is about 8 bits per byte. `HotA_ext.lod` and `HotA_l_ext.lod` are empty
    (0 entries). There are also `HotA.snd`, `HotA_lng.snd` and `HotA.vid`.
- **Maps:** 69 of the installation's 245 maps are HotA's format: format 0x20 (SoD's is 0x1C) and
  sub-version 10. There are 35 HotA generator templates in `HotA_RMGTemplates/*.h3t` (their own
  format). `random_maps/` holds three maps the user's HotA generated.
- **Settings:** `HotA_Settings.ini` (the game's options) and `HotA_Setup.ini` (the version).

## M1 — The reading, the survey and the reference (refined)

Scope: what HotA 1.8.1 changes and adds over SoD, measured and placed. The only code is the
harness's and the readers' local tools. Nothing is decrypted into the repository.

- **T1a — The installation and the reading's map.**
  - HotA 1.8.1's files (sizes, SHA-256) go into `docs/formats/installation.md` in a HotA section.
  - The archives:
    - `HotA.dat`'s container layout;
    - `HotA_lng.lod`'s tables against SoD's (the same columns or new ones);
    - `HotA.lod`'s encryption, read from `HotA.dll` and described in our words, with a local
      decoder that writes into `original-data/hota/`. Where the decoder lives and how it gets its
      key is shown to the user at T1d before any client uses it.
    - The formats of HotA's maps (0x20, sub-version 10, the header's new fields) and of the
      `.h3t` templates, listed but not yet read in full.
  - `HotA.dll`'s map: which of `Heroes3.exe`'s functions it patches (the hooks, by our names in
    `docs/exe/map.toml`) and its own functions by area (battle, adventure, towns, the generator,
    the computer player, the screens). The DLL's own address map is a file next to `map.toml`,
    added by a small `shared/` change.
  - The reading's setup in the cloud sandbox (the staging set).
- **T1b — The survey** (`docs/rules/surveys/E34-hota.md`). It lists every difference of HotA 1.8.1
  from SoD, from the data, the wiki, observation and, where those leave a question, the DLL:
  - content added: factions and towns, creatures and neutrals, heroes and classes, artifacts,
    spells, secondary skills, map objects, terrains and battlefields;
  - SoD's content changed;
  - the rules changed: battle, adventure, towns, heroes, a game's setup and end;
  - the map format, the generator and its templates, and the computer player;
  - the screens, and HD's features that depend on HotA's content (E29 decision 7).

  For each item it gives the source, the domain and the owning lane, and says whether the engine
  already has room for it (ADR-0006's guardrails: counts as parameters, no `match` over the nine
  towns) or needs something E18 must add (a count, a primitive, a rule hook). It ends with a count
  per lane and per class, the size the building's milestones are cut by.
- **T1c — The harness under HotA.** Plain HotA (`h3hota.exe`) runs in the capture harness under
  Wine. The files are staged from the installation into `original-data/`, and HotA's settings are
  written in the staged copy only. One recipe per class is recorded twice: a HotA map loaded, a new
  faction's town screen, a battle with a new creature. The runbook gets a section. If Wine refuses
  HotA, the survey's observations fall back to the user's Windows machine, and the trap is
  recorded.
- **T1d — The checkpoint with the user.** It covers the survey's count, HotA's requirements handed
  to E18 (its refinement next), the reference and the not-built list confirmed, the decoder shown,
  decision 3's reading confirmed, and M2 refined.

Exit: the survey with every difference classed and placed; HotA's archives readable locally (the
decoder's output checked against what the game shows); one HotA screen per class recorded twice
under Wine, identical; E18's HotA requirements written; M2 refined with the user.

## M2 to M7 — Sketched

These start after the base game's epics and after E18's shape (decisions 3 and 4). Their order and
cut are settled at M1's checkpoint.

- **M2 — The `hota` pack:** HotA's tables harvested into `packs/hota/` (the new content, and the
  overrides of SoD's content), and the edition's rules switched on with it.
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

- E18: the extension shape for HotA and WoG (decision 3).
- E11: the edition as pack data, whose shape decision 2 reuses.
