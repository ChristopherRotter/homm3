# E29 — Archive: closed milestones

The open part: `E29-hd-mod.md`; the record of each task: `E29-log.md`. Moved here verbatim.

*Corrected by M1's survey* (`docs/rules/surveys/E29-hd.md` §1, §2.6, §7): plain HD runs HD's own copy of SoD 3.2, not the
Complete's executable; the map's grid is in plain HD too; E33 surveyed its features itself.

## The refinement: what was known (2026-11-30)

The user's HotA installation (`D:\Heroes3\HoMM 3 HotA`, HotA 1.8.1 since 2026-11-30, HD 5.8.0)
holds both products; the HD launcher runs plain HD from it. Read-only, as every installation.

- **HD is one product with one adapter per game.** It detects the executable by the packs in
  `_HD3_Data/Compability/*/Pack.ini`: `Heroes3.exe` of 2 732 032 bytes (byte for byte the
  Complete's, SHA-256 `aac39e8c…`, the build `installation.md` §1 names) is pack `#com_en`
  ("Complete"; settings `sod.ini`; `HD_SOD.dll` 5.0.0.4 and `HW_SOD.dll`); `h3hota HD.exe` is
  pack `#hota` (`hota.ini`; `HD_HOTA.dll` 5.0.0.5 and `HW_HOTA.dll`). Common to both: the core
  `_HD3_.dll` (5.8.0.0: the resolution, the scaling and renderers, the layouts, the threads),
  `HD_Launcher.exe` (5.7.0.7), `patcher_x86.dll`, `h3alloc.dll`, `_HD3_Data/Common` (195 files,
  19 MB: about 150 BMPs and DEFs of HD's own, among them the wider adventure frame's pieces
  `advmap_*`, the frames `hd_fr_*`, the radar's `radar_h`/`radar_v`, the town list `HD_TownS`,
  the quick army management's and the swap manager's buttons, fonts and OpenType icon fonts) and
  `Common/Fix.Cosmetic` (32 corrected sprites, pictures and sounds of the original's, a pack of
  its own). HD adds `hd_crown.p32` and `hd_wrench.p32` to `Data/`; the four original archives
  there are SoD's, untouched.
- **HotA's own files**: `HotA.dll`, `HotA.dat`, `hota_me.dll`, `Data/HotA*.lod`/`.snd`/`.vid`,
  `HotA_lng.*`, the HotA launcher and editors, `HotA_Data/`.
- **What differs by mode** (the ini keys each DLL reads): under HotA only, the health bars
  (`UI.Battle.HpBar`), the map grid (`UI.AdvMgr.Grid`), the town's info delay
  (`UI.Town.InfoTime`), the Scholar's messages skipped, the HotA lobby and HotA's bug-fix hooks;
  under plain HD only, HD+ (the tournament extensions), the map's autofix and no-CD; in both, the
  rest: resolutions and layouts, scaling and renderers, the creature queue, quick army
  management, the swap manager, recruit all, the movement points shown, the scenario manager's
  folders and templates, the confirmations (dig, Town Portal, a spell damaging all, Auto Combat,
  back to the menu), the battle saver and the daily save, the "Fix gameplay bugs" option,
  replayable quick combat.
- The settings: `_HD3_Data/Settings/#default#sod.ini` (109 keys, the defaults) and `sod.ini`
  (the user's); the launcher's and the game's strings: `_HD3_Data/Lang/#en.ini`.
- Under Wine HD warns of some Wine versions for its lobby only; the harness's Wine is to be tried
  at M1 T2.

## M1 — The survey and the reference (closed 2026-12-29)

Scope: what HD changes, measured, and the harness recording it. No client code but the
harness's.

- **T1 — The survey** (`docs/rules/surveys/E29-hd.md`): every feature of plain HD 5.8, from the
  launcher's options, the ini keys, the strings, the art, observation under Wine and, where
  those leave a question, HD's code (decision 5). For each: what it does; its class (layout,
  interface extra, rules toggle, E33's, E34's, not built); the screen and so the lane
  (decision 6); for a rules toggle whether the engine already offers it (the quirks ledger's
  profiles) and which domain lane would build it; the art it needs and what the client draws
  without HD. The HotA-only features (decision 7) with whether they depend on HotA's content.
  The layouts: the resolutions HD offers, where each screen goes at a resolution (the battle,
  the town, the dialogs centred; the adventure screen grown), from HD's settings and
  observation. Ends with the count per lane and per class.
- **T2 — The harness under HD**: plain HD in the capture harness under Wine at a fixed resolution
  (the files staged from the user's HD installation into `original-data/`, never written to the
  installation; HD's settings written in the staged copy), one recipe per screen class recorded
  twice; the runbook's section; the installation's identity (file sizes, SHA-256) in
  `docs/formats/installation.md`.
- **T3 — The checkpoint with the user**: the survey's count, the lanes' split (decision 6), the
  rules toggles placed in the domain lanes' inboxes, M2 refined.

Exit: the survey with every feature classed and placed; one HD screen per class recorded twice
under Wine, identical; M2 refined with the user.
