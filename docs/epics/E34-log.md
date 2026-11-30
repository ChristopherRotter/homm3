# E34 — log

The full record of E34's done tasks, newest first. The epic file keeps one line per done task.

## M1 T1a — The installation and the reading's map (2026-11-30, `hota/e34-t1a`)

Read in a cloud sandbox from the user's HotA 1.8.1 installation (staged into
`original-data/hota/install/`) and, for the big archives' directories, by a script on the user's
computer (`docs/lanes/hota/tools/scan_install.py`). The findings are in
`docs/rules/surveys/E34-installation.md`; the patch map in `docs/exe/hota-map.toml` (its own
`shared/e34-hota-map` pull request, `docs/exe/` being shared).

- **Where the facts went:** the lane's survey file `E34-installation.md`, not a HotA section of
  `docs/formats/installation.md` as the epic said: that file is the battle lane's, and a
  cross-lane change needs the user's consent. A pointer there can come later.
- **The reference executable:** `HotA.dll` patches `h3hota.exe`, the game in SoD 3.2's (H3API's)
  layout with a stub that loads `hota.dll` and calls `MainProc`, not the GOG build. The epic's
  refinement had it patching the Complete's `Heroes3.exe`; corrected there. The builds' functions
  pair almost one to one (7 304 identical of 7 742, 395 paired by position), which the hook reader
  uses to name HotA's targets by `map.toml`'s names. Addresses of `h3hota.exe` are written `H:`
  + six digits in the docs (a trap in `TRAPS.md`).
- **`HotA.dat`:** `HDAT`, version 2, 433 entries of key, path, nine strings, an optional record in
  the game's layouts (50 creatures of 116 bytes, 59 heroes of 92, 6 classes of 64, 45 town
  tables) and a few integers; 271 entries are text tables only.
- **`HotA_lng.lod`:** 59 of SoD's 60 table names plus `NEWTUT.TXT`; 24 identical to SoD's, 35
  changed (8 with more rows: `HCTRAITS`, `HOTRAITS`, `HeroSpec`, `artraits`, `SeerHut`, `EDITRCMD`,
  `randtvrn`, `Help`). `CRTRAITS` keeps SoD's 186 rows: HotA's new creatures are in `HotA.dat`.
- **`HotA.lod`:** not encrypted. The header's u32 at offset 12 is a key; entries hold the FNV-1a
  32 hash of the lower-case name and offset, size and compressed size xored with the key; the
  data are plain zlib. `hota_lod.py` lists all 5 232 entries and rewrites a plain LOD; it names
  4 096 (78 %) by hashing candidate names. The repo's readers open the result: 1 783 DEFs, 1 946
  PCXs, 1 106 MSKs and 13 tables decode; 265 `P32F` pictures, 25 `D32F` DEFs (32-bit formats) and
  30 DEFs whose frame sizes count the header do not yet (the client lanes', at M5).
- **Maps and templates:** 69 maps of format 0x20 sub-version 10 in `Maps/`, 26 of sub-version 6
  in `random_maps/`; VCMI reads HotA maps only up to sub-version 3. The 35 `.h3t` templates are
  tab-separated text.
- **`HotA.dll`:** patches through `patcher_x86.dll`, each patch's target and handler encoded at
  its installer's call site (8 067 sites, 2 419 installers). The hook reader
  (`docs/lanes/hota/tools/hota_hooks.sh`: a static pass for the arguments, then the installer and
  its apply method emulated with unicorn against a stand-in patcher) decodes 8 066: 3 922 low
  hooks, 1 818 dwords, 949 high hooks, 818 data patches, 471 bytes, 57 jumps, 31 assembled
  patches. 7 963 land in 1 692 GOG functions (99 % at an identical instruction); by area
  (inferred): adventure 551 functions, battle 305, screens 260, towns 193, computer player 144,
  generator 129, resources 90. About 3 958 distinct handlers.
- **Checked:** the decoded archive with the repo's Rust readers (a throwaway check program, not
  committed); the hook decode against the code it lands in (all 348 `call`-type high hooks land on
  a `call` in `h3hota.exe`, 574 of the 577 function-replacing ones on a function start of
  `scripts/exe.py`'s bounds, the archive hooks on the archive functions); the tools rerun from
  scratch reproduce `hota-map.toml` byte for byte.
- **For T1d:** the decoder (`hota_lod.py`) needs no key from the DLL, only the archive's own
  header; the names are the open part. Show it with the hook reader.
