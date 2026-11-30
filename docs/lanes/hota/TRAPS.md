# HotA lane — standing traps

Grouped by area. Read the group for the area your task touches; delete a trap when it stops applying, merge duplicates, add a new one under its area (a trap of every lane goes into `docs/HANDOFF.md` or the topic doc).

## The installation

- `D:\Heroes3\HoMM 3 HotA` holds HotA and HD together. HD keeps its own patched copies of `HotA.dll`, `HotA.dat` and `hota_me.dll` in `_HD3_Data/` (`*_181fix`): read the ones in the installation's root, the files plain HotA loads.
- `HotA.lod`'s directory is encrypted too: a LOD reader lists scrambled names. `HotA_lng.lod` is a plain LOD; `HotA_ext.lod` and `HotA_l_ext.lod` are empty.
- `HotA.dll` is dated the day 1.8.1 was installed (2026-11-30); an update by HotA's launcher changes it. Check its SHA-256 against `docs/rules/surveys/E34-installation.md` §1 (and `docs/exe/hota-map.toml`'s `dll_sha256`) before a reading; on a new one rerun `docs/lanes/hota/tools/hota_hooks.sh`.
- `HotA.lod` stores no names, only FNV-1a hashes of them: `hota_lod.py` names 78 % of the entries by trying candidates. An entry it cannot name keeps `#<hash>.<kind>`; a new source of names goes into its `--names`/`--scan`, not a hand-written list in the repo.

## Reading `HotA.dll`

- **HotA runs on `h3hota.exe` (SoD 3.2's layout, H3API's addresses), not on the GOG `Heroes3.exe` that `docs/exe/map.toml` and `scripts/exe.py` describe.** Every address the DLL patches is `h3hota.exe`'s. Carry it to the GOG build with the hook reader's pairing (`hota-map.toml`'s `h3hota` field), never by H3API's average shift.
- Write `h3hota.exe` addresses as `H:` + six digits in docs: `check-exe-map` reads every `0x` + six hex digits in `docs/`, `crates/` and `clients/` as a GOG address and fails when `map.toml` has no entry for it.
- The DLL's patch targets and handlers are encoded at each installer's call site and decoded only when applied: a target read straight off a `push` is wrong. Use `hota-map.toml` or rerun the hook reader (unicorn, `pip install capstone pefile unicorn`).

## The art (for the client lanes at M5)

- `HotA.lod` has 265 `P32F` pictures and 25 `D32F` DEFs (32-bit formats SoD has not), and 30 classic DEFs whose frame `size` counts the 32-byte frame header (SoD's does not): `h3-assets` reads none of them yet (`E34-installation.md` §4).
