# E29 — The HD mod's content: layouts, interface extras and fix toggles

Status: **refined** (2026-11-30, M0, with the user); M1 refined, M2 to M4 sketched; starts once
the base game's clients are done (E27 for the client lane, E24 for the map-client lane).
Lanes: **client** and **map-client**, split by screen (decision 6); the epic file is the client
lane's. Follows E17, E24 and E27 (the compositor, the layouts as data, the capture harness under
Wine). The modern graphics options of the old sketch moved to E32 (decision 4).

## Goal

What the HoMM3 HD mod (baratorch's, version 5.8.0 at the refinement) adds to the plain game,
recreated truthfully: its resolutions and layouts, its interface extras and its toggles for the
original's bugs that the engine does not offer yet. Plain HD is the reference, checked to the
pixel under Wine as the original is at 800 × 600; the original's look at 800 × 600 stays the
default.

## Decisions

The user, 2026-11-30 (M0):

1. **The scope is HD's content but two families.** Layouts, the client's interface extras and the
   bug-fix toggles the engine does not offer yet are E29's. HD's **simultaneous turns** and its
   **tournament features** (HD+: the PvP options, the Tournament Rules, the timers, the coin flip,
   the bans) follow in E33; HD's online lobby is not built (the project's own server, E16, E28,
   E21). A comprehensive survey at the start (M1 T1) establishes the differences between plain
   HD and the original, feature by feature.
2. **The reference is plain HD** (`Heroes3.exe` with HD, HD's pack `#com_en`), recorded by the
   capture harness under Wine at chosen resolutions; an HD layout is checked to the pixel as the
   original's screens are. HD under HotA (`h3hota HD.exe`) is not a reference: `HotA.dll` draws
   part of what it shows.
3. **HD's own art is read from an HD installation when one is configured**, at run time like the
   original's archives, never committed (ADR-0009); without one, the client builds what HD's art
   would show from the original's pieces (the wider frames) or draws its own (the new buttons).
   The client works without HD installed.
4. **The modern graphics options split off** into E32 (a sketch): a modern shadow, maybe a
   24-bit frame, the ADR-0020 amendment with the first option (`lanes/client/NOTES.md`,
   "Options and layouts"). They are not HD content.
5. **HD is read as the base game is** (`docs/exe/README.md`): its DLLs may be read where
   observation leaves a question, under the same rules (addresses, our names, layouts and findings
   in our own words are committed; never HD's binaries, a listing or decompiled code). Its ini
   files, strings and art are data read from the installation, never committed.
6. **The lanes split by screen** if the survey finds roughly equal shares: the battle screen and
   the shell's screens to the client lane, the adventure screen and the screens play opens from it
   (hero, town, kingdom, exchange, the dialogs over the map) to the map-client lane. If one side
   holds most of the work, that lane takes the epic whole once its other work runs out. Either
   way **the base game is finished first**: E29 starts after E27 (client) and E24 (map-client).
   M1 T1's count settles it, at M1's checkpoint with the user.
7. **HD's features that work only under HotA are E29's too** (the health bars in battle, the
   adventure map's grid, the town's info delay, skipping the Scholar's messages), as options of
   the SoD game, **unless one depends on HotA's content**; those go to E34 (HotA's content, a
   sketch).

## What is known (the refinement, 2026-11-30)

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

## M1 — The survey and the reference (refined)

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

## M2 to M4 — Sketched

- **M2 — The layouts**: the client at HD's resolutions, the layout format growing what a
  resolution needs (the battlefield's origin and viewport, `lanes/client/NOTES.md`; the
  adventure view's size and the frame's pieces), each screen checked against HD's captures; the
  shell's, the battle's and the adventure screen's in their lanes.
- **M3 — The interface extras**: the creature queue, quick army management, the swap manager,
  recruit all, the movement points, the confirmations, the scenario manager's folders, the HotA-
  only extras that need no HotA content, as the survey lists them; each an option of the client,
  off reproducing the original.
- **M4 — The fix toggles**: HD's fixes of the original's bugs the engine lacks, each a choice of
  the setup the engine's lane builds (the quirks ledger's profiles) and the client offers; the
  domain lanes' parts through their inboxes.

## Later (other epics)

- E32: the modern graphics options (decision 4).
- E33: HD's simultaneous turns and its tournament features (decision 1).
- E34: HotA's content, with HD's features that depend on it (decision 7).
