# E35 — archive: closed increments

Moved out of `E35-wog.md` verbatim when an increment closes, so that the epic file holds what is
open and the decisions that apply to the whole epic. Each task's full record is in `E35-log.md`
(grep its id).

## Increment 1 — the reading, the oracle, the survey (closed 2026-12-01 at T1f, WOG-Q5)

- **T1a The catalogue of the installed ERA build** — done 2026-11-30: 560 files copied into
  `original-data/wog/era-2.304/`, the survey's §1 (`docs/rules/surveys/E35-wog.md`), the hashes
  in `E35-wog-era-2.304-files.tsv`; `h3era.exe` is WoG's `H3WOG.EXE` on SoD 3.2's code. Record:
  `E35-log.md`, `## T1a`.
- **T1b Sourcing WoG 3.58f** — done 2026-11-30: the sources and their licences, read for facts
  only (decision 7, WOG-Q2); 3.58f catalogued from its package (the survey's §2, the hashes in
  `E35-wog-3.58f-files.tsv`): `h3wog.exe` has `h3era.exe`'s base byte for byte, WoG's section
  rebuilt; not installed (the installer fails on the user's systems; a manual installation is
  possible, needed only if T1d chooses observation in 3.58f). Record: `E35-log.md`, `## T1b`.
- **T1c The diff** — done 2026-11-30: tables field by field, the scripts paired (ERA's number is
  78 − the classic one), WoG's code section matched function by function with the hook tables
  (survey §3; listings on the PC, `original-data/wog/listings/`). The game plays `ZCrTrait.txt`;
  the numbers differ only in `zcrtrait`, `crexpbon` and the object lists; both builds hook the same
  326 SoD sites. Record: `E35-log.md`, `## T1c`.
- **T1d The survey** — done 2026-11-30: every core feature (17 entries), the 233 option numbers
  and ERA's fixes, each with its lanes, draws, difference between the builds, size and class
  (survey §4); the checkpoint answered decisions 1 and 3 and the order (decisions 8 to 11,
  WOG-Q3). Record: `E35-log.md`, `## T1d`.
- **T1e The ADR draft** — done 2026-11-30: `docs/lanes/wog/adr-drafts/wog-extension.md` (the pack,
  options, switches by the packs' precedence, two ERA profiles, WoG's flags, the state, who builds
  what, maps, ERM, randomness, sources, the vision), WoG's requirements for E18 with the switches
  and the profiles' flags (survey §5); reviewed (decisions 12 to 15, WOG-Q4); ADR-0009 amendment 4
  and the vision in `shared/e35-t1e`. Record: `E35-log.md`, `## T1e`.
- **T1f The cut** — done 2026-12-01: increments 2 to 14, each with its owners, options, rules'
  homes, ledger entries and exit; increment 2 refined (T2a to T2f); the checkpoint (decisions 16
  to 19, WOG-Q5). Record: `E35-log.md`, `## T1f`.

**Increment 1's exit:** both builds catalogued with hashes (or 3.58f's absence recorded with the
user's decision); every WoG feature and ERA fix in the survey; decisions 1 and 3 answered; the
ADR draft reviewed; increments 2 onwards cut.

## What the first look found (2026-11-30, the refinement; the user's `D:\Heroes3\HoMM 3 WoG`)

- **The install is ERA, not classic WoG.** ERA Project assembly **2.304** (`ERA_Project.ini`,
  `CHANGELOG.md`): `h3era.exe` (3 801 088 bytes, SHA-256 `451e208c…`) with `era.dll`
  (`ced15e83…`), HD Mod's DLLs, a Lua runtime and a mod loader. WoG itself is the mod
  `Mods/WoG` "In The Wake Of Gods (Core)" **3.9.20** (priority −4), plus `Mods/WoG Scripts`.
  ERA's changelog warns that **ERA 3.0.0 rewrites every WoG object and script**: the
  installation is a moving target and must be pinned by hashes.
- **Same SoD base as the engine's.** The install's `Heroes3.exe` (`aac39e8c…`) and
  `Data/H3bitmap.lod` (`774cbfa7…`) are byte-identical to the GOG Complete installation's
  (`installation.md` §1). WoG is a delta over data and code the project already maps.
- **WoG's data:** `Mods/WoG/Data/hmm35wog.pac`, a LOD archive of 925 entries (474 DEF, 336 MSK,
  78 TXT, 25 PCX, 12 FNT); `wog.snd`, `wog.vid`, `wog_objects.snd`, `wog_png_data.zip`,
  `wog_lang.zip`, `campaigns_data.pac`. The text tables that change or are new against SoD's:
  `crtraits.txt` 202 → 232 lines (the new creatures), `sptraits.txt` 1 126 → 1 273,
  `zcrtrait.txt`; **stack experience** `crexpbon.txt` (919 lines), `crexpmod.txt`, `zcrexp.txt`;
  **Commanders** `znpc00.txt` (1 105), `znpc01.txt`; **WoGify options** `zsetup00.txt` (311),
  `zsetup01.txt`; objects `zobjcts.txt`, `zaobjts.txt`, `zeobjts.txt`, `zcrbank.txt`,
  `zdwell8.txt`, `zghost.txt`, `zsphinx0.txt`; battle and town texts `ztbatle.txt`,
  `ztbuild.txt`, `ztcommn.txt`; WoG's own `rmg.txt` and `objects` lists.
- **WoG's scripts:** `Mods/WoG Scripts/Data/s`, **92 `.erm` scripts** (with `.ert` text
  files): the WoGify options (Enhanced Commanders, Enhanced Monsters, Creature Relationships,
  Karmic Battles, Battle Extender, Rebalanced Factions, Week of Monsters, the 8th-level
  dwellings, the new objects' behaviour, …) and `9000 wog - stdlib.erm`/`consts.erm`.
- **WoG's code** is not one executable: `h3era.exe`, `era.dll`, the plugins in
  `Mods/WoG/EraPlugins` (27 `.era`/`.dll`, one off, as T1a counted: `game bug fixes
  extended`, `wog native dialogs`, `Objects_WoGObjectsExtender`, `Objects_CreatureBanksExtender`,
  `ERA_DwellingsExtender`, `XXL`, …) and **33 binary patches** in `EraPlugins/AfterWoG` (12
  `.off`). `DebugMaps/`
  ships symbol maps (`.dbgmap`) for most plugins, a reading aid.
- **Not WoG, in the same install:** HotA objects bundled inside the WoG mod
  (`wog_HotaObjects.pac`, `wog_HotaCreatureBanks.pac`, `Objects_CommonHotaObjectsPack.era`);
  `WoG Fix Lite`; community mods (Advanced Classes, AMER HumanAI, Difficulty Mod, Mixed
  Neutrals, Enhanced Henchmen, 10SSkills, BattleQueue, TrainerX, …; `Mods/list.txt`).
- **Documentation shipped:** `Help/wog features.html`, `Help/ERM-Help.chm`, ERA's manual and
  changelogs. Public: WoG 3.58f (2004) is the last classic release; its source code was released
  later (licence to establish, T1b).
