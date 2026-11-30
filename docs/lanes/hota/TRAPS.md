# HotA lane — standing traps

Grouped by area. Read the group for the area your task touches; delete a trap when it stops applying, merge duplicates, add a new one under its area (a trap of every lane goes into `docs/HANDOFF.md` or the topic doc).

## The installation

- `D:\Heroes3\HoMM 3 HotA` holds HotA and HD together. HD keeps its own patched copies of `HotA.dll`, `HotA.dat` and `hota_me.dll` in `_HD3_Data/` (`*_181fix`): read the ones in the installation's root, the files plain HotA loads.
- `HotA.lod`'s directory is encrypted too: a LOD reader lists scrambled names. `HotA_lng.lod` is a plain LOD; `HotA_ext.lod` and `HotA_l_ext.lod` are empty.
- `HotA.dll` is dated the day 1.8.1 was installed (2026-11-30); an update by HotA's launcher changes it. Check its SHA-256 against `installation.md` before a reading.
