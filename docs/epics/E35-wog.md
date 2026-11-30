# E35 — In the Wake of Gods (WoG)

Status: **refined** 2026-11-30 (WOG-Q1), increment 1 in progress (T1a to T1e done 2026-11-30; oracle ERA 2.304, WOG-Q3; the ADR draft reviewed, WOG-Q4) · Lane: **wog** (code
`WOG`, opened at this refinement) · Builds on: the `sod` pack and every lane's rules; E12 (map
objects) for WoG's objects; **E18** (the extension shape for HotA and WoG, HTA-Q1): this epic's
survey writes WoG's requirements for it, as E34's writes HotA's, and the building rests on it

## Goal

A game can be played with WoG's rules and content, truthful to one pinned WoG build, as a pack
set on top of `base` + `ab` + `sod`: WoG's core (Commanders, stack experience, the new creatures,
artifacts, heroes' specialties and objects) and its optional WoGify scripts, the scripts ported
natively as ruleset options rather than interpreted. Which WoG build is the oracle, and which
fixes count as WoG, is settled by increment 1's survey, not assumed.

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

## Decisions at the refinement (the user, 2026-11-30, WOG-Q1)

1. **The oracle is settled by a survey, not now.** Increment 1 compares classic **WoG 3.58f**
   with the installed **ERA 2.304 + WoG 3.9.20** and the user chooses at its checkpoint (one of
   them, or one pinned with the other's differences as a profile). Whatever is chosen is pinned
   by hashes; ERA's later releases are not followed.
2. **The WoGify scripts are ported natively** as ruleset options, each a rule with an id, a
   source and a test. **No ERM interpreter**: ADR-0006's Tier 4 stays out. A map's own ERM
   scripts do not run; such a map imports without them, with a warning.
3. **The mod set leans to WoG core + WoG Scripts + ERA's fixes**, settled at the same
   checkpoint as decision 1 (each fix classified like the quirks ledger: a slip `faithful`
   keeps, a `fixed` profile, or an exploit always fixed). The bundled HotA objects and the
   community mods are out.
4. **A lane of its own**, `wog` (code `WOG`), opened now for the reading; increment 1 writes
   only new files (no rule code). The building waits for the base game's epics the features
   rest on (E10, E12) and for E18's shape; its split between the wog lane's own crates and the
   owning lanes' queues is the ADR draft's (T1e).
5. **A checkpoint with the user per increment** (the domain lanes' way), and inside increment 1
   at T1b (sourcing), T1d (the survey: decisions 1 and 3) and T1e (the ADR).
6. **The installations are read-only** (AGENTS.md, extended to every folder the user connects:
   `HoMM 3 WoG`, `HoMM 3 SoD`, `HoMM 3 HotA`, `HoMM 3 Complete`). What is needed is copied
   into `original-data/wog/` (gitignored); nothing original is committed (ADR-0009). WoG's
   harvested gameplay data and names go into a `wog` pack (Q13's rule).

**Decision at T1b** (the user, 2026-11-30, WOG-Q2):

7. **WoG's and ERA's sources are read for facts only**, as `Heroes3.exe` is (ADR-0009
   amendment 3): the released WoG source (`GrayFace/wog`, 3.59 alpha), ERA's engine
   (`ethernidee/era`, `vfs`, `b2`), the ERM scripts and the ERA package
   (`ERA-Projects/era-project-eng`, MIT, "Copyright (c) 2023 ERA-Projects", binaries only) are
   read for insight; what is committed is findings in our own words and numbers, with addresses,
   file and function names as pointers; no code of theirs is copied, translated or ported. The
   two source repositories carry no licence; the package's MIT notice is not taken to cover the
   WoG team's, Berserker's or 3DO's work bundled in it. T1e's ADR draft carries the rule into
   ADR-0009. Decision 1 stands: 3.58f is sourced (the user provides its installer).

**Decisions at T1d** (the user, 2026-11-30, WOG-Q3; the survey's §4):

8. **The oracle is ERA 2.304 + WoG 3.9.20 as installed**, pinned by the catalogue's hashes
   (survey §1, `E35-wog-era-2.304-files.tsv`). 3.58f's differences stay recorded in the survey
   (§3, §4.4), not built; its 17 options of its own are not built. Observation runs in a copy of
   the installation with the mod list cut to WoG, WoG Scripts and Era Erm Framework (decision 6).
   ERA's fixes of WoG's own bugs are therefore simply the oracle's behaviour (no flag; agent's
   reading, to confirm at T1e). *T1e: replaced by decision 13 (flags).*
9. **ERA's fixes of SoD's own bugs are an ERA profile** (the user's own answer, over "fixed
   whenever WoG is on", keeping SoD's profiles, and a flag per fix): a named profile that, when
   chosen, sets each SoD bug ERA fixes to fixed, through the base game's quirk flags (new flags
   where the ledgers hold none; survey §4.3's first three groups). `faithful` and `strict-fixed`
   keep their meaning with or without `wog`; the `wog` pack switches no flag by itself.
10. **ERA's rule changes shipped as fixes are optional switches** (the user's own answer, over
    rules always on with `wog` and leaving them out): luck, the starting armies, the towns' first
    dwellings, the computer's spoils, poison and Dispel, Shackles of War and the rest of §4.3's
    fifth group. They will overlap or collide with HotA's changes to the same SoD rules, so a
    switch is built so that **either ERA's or HotA's behaviour can be plugged in** (a value per
    variant, not a WoG-only boolean): a requirement for E18's shape, handed over at T1e beside
    E34's.
11. **The build: the core, then every WoGify option**: the pack and the options registry; stack
    experience; Commanders; the new creatures with the 8th level and their dwellings; the
    artifacts, banks and objects (after E12); then the options by lane, the 88 on by default
    first. The 18 interface-only options go to the clients' queues; exploits are always fixed;
    interface, crashes, ERM and ERA's platform stay out (§4.3).

**Decisions at T1e** (the user, 2026-11-30, WOG-Q4; the review of the ADR draft
`docs/lanes/wog/adr-drafts/wog-extension.md` and the survey's §5):

12. **Two ERA profiles** (the user's own answer, refining decision 9): **`era-base`** fixes the SoD
    bugs ERA fixes and keeps the bugs ERA 2.304 has (SoD's, WoG's, its own); **`era-fixed`** also
    fixes ERA's and WoG's own bugs as they are found. Both in `base` beside `faithful` and
    `strict-fixed` (the session's placement: any pack set).
13. **ERA's fixes of WoG's own bugs get flags** (over the oracle without a flag, recommended), in a
    WoG ledger (`WOG-QUIRK-<n>`): `faithful` replays 3.58f's bug, both ERA profiles have ERA's fix,
    `strict-fixed` fixes it; exploits fixed in every profile. Replaces decision 8's last sentence.
14. **The switches' mechanism is E18's** (the user leans to the edition's default with a choice
    at setup) and the user's model is **the packs' precedence**: when two packs change the same
    game aspect, the last applied wins; the user ranks WoG and HotA; a higher pack's variant
    behind a toggle that is off in the profile yields to the lower pack's (then SoD's). Handed to
    E18 (survey §5.1 W4, W16) and the hota lane's inbox.
15. **The split** (recommended): the wog lane builds `packs/wog/`, WoG's harvest (a `wog` module
    of `h3-harvest`) and a pure crate `h3-wog` (ranks, merging, gains, the Commander's model,
    WoGification; the shared layer like `h3-heroes`, never used by the battle); the owning lanes
    build their rules from their inboxes; the shared parts (registries, seam fields) are E18's.
    The session's proposals of the refinement (the pack, options as a closed registry, the new
    state with the bench gate, the vision's amendment, E18's shape) are in the ADR draft.

## Scope

- Sourcing and cataloguing the WoG builds (ERA 2.304 as installed; WoG 3.58f from the user's
  media or the official release).
- A diff between them: text tables field by field, scripts script by script, code by
  function where the executables allow it.
- A survey of every WoG feature (core and each WoGify option): what it changes, which lane's
  rules, its sources, its differences between the two builds, a size estimate; each ERA fix
  classified.
- An ADR draft: WoG as packs and options, its new state, its seams with each lane, ERM's
  exclusion, WoG's requirements for E18.
- Then, cut after T1e: the `wog` pack harvested; stack experience; Commanders; the new creatures'
  abilities; the artifacts; the new objects (after E12); the WoGify options in batches by lane;
  the clients' WoG assets.

**Non-goals:** an ERM interpreter or Lua; maps' own ERM scripts; ERA's platform (mod manager,
plugin API, its UI framework); HotA content (E34); the community mods; ERA 3.0
and later; WoG campaigns (E20's, if ever); WoG's map editor; HD Mod features (E29); training the
AI on WoG (a later AI epic, after the pack set exists).

## Increment 1 — the reading, the oracle, the survey (refined)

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
- **T1f The cut** of increments 2 onwards, each with its owner, rules, ledger entries and exit.

**Increment 1's exit:** both builds catalogued with hashes (or 3.58f's absence recorded with the
user's decision); every WoG feature and ERA fix in the survey; decisions 1 and 3 answered; the
ADR draft reviewed; increments 2 onwards cut.

## Increments 2 onwards (sketch; cut at T1f)

| Inc | Scope | Owners (proposal) |
|---|---|---|
| 2 | The `wog` pack: creatures, artifacts, spells' texts, heroes' specialties, objects' data harvested; the options registry; a game set up with `wog` | wog, battle (harvest) |
| 3 | Stack experience: ranks, bonuses, the experience gained in battle | wog with battle |
| 4 | Commanders: classes, skills, the battle stack, revival, the adventure side | wog with battle, adventure, town |
| 5 | The new creatures' abilities and the 8th-level dwellings | wog with battle, town |
| 6 | The new objects (after E12) | wog with adventure |
| 7+ | The WoGify options, in batches by lane; the clients' WoG assets and screens | wog, the owning lanes, client, map-client |

## Exit criteria

1. The oracle pinned by hashes in the catalogue; the mod set and each fix's class decided.
2. The ADR accepted (within E18's shape); every feature the user chose is a rule with its source, built and tested
   with and without `wog`, under each option it depends on.
3. The `wog` pack harvested from the oracle's data; nothing original committed.
4. Games without `wog` unchanged (replays' hashes untouched by WoG's code paths).
5. Full `cargo xtask verify` green, including `--with-original-data` with WoG's data staged.

## Leads and risks

- **A moving target.** ERA changes WoG release by release (3.0.0 rewrites it all). Pinning by
  hashes is the only defence; a later ERA is a new decision, not an update.
- **Where the code is.** Classic WoG patches the executable; ERA spreads it over `h3era.exe`,
  `era.dll`, plugins (Delphi and C++) and binary patches. A function-level diff against SoD's map
  may cover only part of it; the scripts and the documentation are then the main sources, and
  observation (experiments in the oracle) settles conflicts.
- **SoD 3.2 and SafeDisc.** Classic WoG was built on SoD 3.2; E11 found SoD 3.2's retail
  executable SafeDisc-encrypted (`docs/lanes/battle/e11-sod32-findings.md`). WoG's executable may
  be unprotected or not: T1b finds out, and E11's T1 may share the finding. *T1b:* neither
  `h3wog.exe` nor `h3era.exe` is protected; both carry SoD 3.2's code readable (survey §1.1, §2.4).
- **Licence.** The WoG source's licence is unknown here; ERA's components may each carry their
  own. Nothing is read or ported before the user answers (ADR-0009). *T1b:* no source carries a
  licence but ERA's package (MIT); the user's answer is decision 7 (read for facts only).
- **Scale.** 92 scripts and a large core: the survey's estimates and T1d's choice keep the build
  to what the user wants. Options interact (Enhanced Commanders with Commanders, Karmic Battles
  with Creature Relationships); the survey records each dependency.
- **Truthful randomness.** ERM scripts draw from WoG's own random stream; reproducing a script's
  outcome means reproducing its draws in order, as E14 does for the generator.
- **The hot path.** Stack experience and Commanders add per-stack and per-side data to the
  battle; the bench gate applies from the first build, and a game without `wog` must not slow.
- **Per-player options.** The WoGify dialog is per player and saved per setup; who decides a
  game's options (the host, the map, the server) is the ADR's.
