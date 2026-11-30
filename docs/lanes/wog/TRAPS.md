# WoG lane — standing traps

Grouped by area. Read the group for the area your task touches; delete a trap when it stops applying, merge duplicates, add a new one under its area (a trap of every lane goes into `docs/HANDOFF.md` or the topic doc).

## The installation

- `D:\Heroes3\HoMM 3 WoG` is **ERA 2.304**, not classic WoG: WoG is the mod `Mods/WoG` (3.9.20) plus `Mods/WoG Scripts`, run by `h3era.exe` and `era.dll`. The other folders in `Mods/` are community mods and out of scope (WOG-Q1); `Mods/list.txt` is the active load order.
- The WoG mod bundles HotA objects (`wog_HotaObjects.pac`, `wog_HotaCreatureBanks.pac`, `Objects_CommonHotaObjectsPack.era`): not WoG content (E34's).
- `EraPlugins/AfterWoG/*.bin.off` and `*.dll.off` are switched off; only the files without `.off` load.
- The installation's `Heroes3.exe` and `Data/H3bitmap.lod` are byte-identical to Complete's (`installation.md` §1): SoD's addresses in `docs/exe/map.toml` apply to `Heroes3.exe`, not to `h3era.exe`.
- ERA updates itself through Heroes Launcher; check the hashes in the survey's §1 before a reading.
