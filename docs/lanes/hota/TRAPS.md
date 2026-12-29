# HotA lane — standing traps

Grouped by area. Read the group for the area your task touches; delete a trap when it stops applying, merge duplicates, add a new one under its area (a trap of every lane goes into `docs/HANDOFF.md` or the topic doc).

## The installation

- `D:\Heroes3\HoMM 3 HotA` holds HotA and HD together. HD keeps its own patched copies of `HotA.dll`, `HotA.dat` and `hota_me.dll` in `_HD3_Data/` (`*_181fix`): read the ones in the installation's root, the files plain HotA loads.
- `HotA.lod`'s directory is hashed (a key at offset 12): `h3_formats::lod` refuses it (E18's CT-29); read it with `h3_harvest::hota::lod`. `HotA_lng.lod` is a plain LOD; `HotA_ext.lod` and `HotA_l_ext.lod` are empty.
- Staging `Data/HotA.lod` (111 MB) from the user's computer outlasts one `device_stage_files` call ("wall-clock timeout", state uploading): call it again for the same path within five minutes and it completes.
- `HotA.dll` is dated the day 1.8.1 was installed (2026-11-30); an update by HotA's launcher changes it. Check its SHA-256 against `docs/rules/surveys/E34-installation.md` §1 (and `docs/exe/hota-map.toml`'s `dll_sha256`) before a reading; on a new one rerun `docs/lanes/hota/tools/hota_hooks.sh`.
- `HotA.lod` stores no names, only FNV-1a hashes of them: `hota_lod.py` and `h3_harvest::hota::names` name 80 % of the entries by trying candidates (the same names). An entry neither can name keeps `#<hash>.<kind>`; a new source of names goes into both (`--names`/`--scan`, and `hota::SCANNED` or `NAME_LISTS` with `LOD_NAMED` raised), not a hand-written list in the repo. A change to one naming is checked against the other's listing (`E34-log.md`, `## M2 T2a2`).

## The harvest module (`h3_harvest::hota`, M2)

- `cargo xtask verify --scope hota` runs no clippy and no tests: the lane owns paths inside the battle lane's `h3-harvest`, not a crate. Run `cargo clippy -p h3-harvest --all-targets -- -D warnings` and `cargo test -p h3-harvest` yourself; a change to `lib.rs` or the `original_data` example is `cross-lane` (`cargo xtask check-lane --cross-lane`).
- The check on the user's files is `cargo run -p h3-harvest --example original_data -- original-data/install` (HotA's part reads `original-data/hota/install/`, and names only when `original-data/hota/scan/` has the two lists: about 27 s, else 11 s and a "naming skipped" note); `--with-original-data` also needs the game's staging set. `hota_list` against the Python tools is the acceptance's comparison (`E34-log.md`, `## M2 T2a1`, `## M2 T2a2`).

- **`bench-check` in a cloud sandbox may count 3 to 7 % too much** on workloads that allocate (the `fork-*` ones first): the image preloads a library that wraps `malloc` (`callgrind_annotate` shows `malloc [/usr/local/lib/stops-python-without-memory.so]`; 2026-12-29: that share was `fork-xl-144`'s whole +6.8 %). Measure `master` in the same sandbox before looking for a cause; CI's `bench` job is the record.
- **The pack (`hota::pack`, from T2b):** every file is generated; `adventure.toml` starts with the hand-written `crates/h3-harvest/src/hota/adventure.toml`. After a change to the module, that file, its `gapfill.toml` or a pack below: `cargo run -p h3-harvest --example hota_pack -- original-data/hota/install packs`. A new entry needs its `# original id <n>` right after its `id` (`numbers.toml` is read from the texts). A new faction needs its `[[altar_faction]]` row in that hand-written part, or no game with `hota` loads.
- **`HotA.dat`'s `mapeddescr0` (string 7) says in a line what every map object does**, with amounts and chances (the map editor's help): compare a code reading with it first. The new objects are code objects by class and subclass (survey §1.6 has their addresses).
- **A new file in `packs/hota/`** is covered by `packaging/archive_files.py`'s `packs/hota/*` (left out until M3); git must track it before `check-packaging` sees it.

## Reading `HotA.dll`

- **HotA runs on `h3hota.exe` (SoD 3.2's layout, H3API's addresses), not on the GOG `Heroes3.exe` that `docs/exe/map.toml` and `scripts/exe.py` describe.** Every address the DLL patches is `h3hota.exe`'s. Carry it to the GOG build with the hook reader's pairing (`hota-map.toml`'s `h3hota` field), never by H3API's average shift.
- Write `h3hota.exe` addresses as `H:` + six digits in docs: `check-exe-map` reads every `0x` + six hex digits in `docs/`, `crates/` and `clients/` as a GOG address and fails when `map.toml` has no entry for it.
- The DLL's patch targets and handlers are encoded at each installer's call site and decoded only when applied: a target read straight off a `push` is wrong. Use `hota-map.toml` or rerun the hook reader (unicorn, `pip install capstone pefile unicorn`); the reader also rewrites `docs/exe/hota-map.toml` with `map.toml`'s newer names, a shared file: `git checkout` it unless you mean to.
- **A game table HotA enlarges** (per town, class, creature, …) lives behind a pointer in the DLL's data, filled at start-up: the patched operand decodes to a meaningless number (`WriteDword` of a run-time value). Find the pointer at the installer's site (`mov [0x1064…], esi`, the game's own table pushed for the copy), then its other references: they write the new rows (`E34-hota.md` §1.1, "Read at M2 T2b").

- **A stretch of the game's code left out** is the kind `skip` of `hota-map.toml` (since M2 T2e; before, 42
  such patches were missing: their installer 0x10049850 is called without the patcher object). A function
  without a hook may still be changed: look at its `kinds` before concluding "HotA leaves this alone".
- **Where HotA changes the game's tables:** the start-up routine 0x10161160, listed by table in the
  survey's §2 ("Read at M2 T2d1"). Its writes go through HotA's pointers (0x10646200 to 0x106467F0),
  never the game's. A linear search for a pointer must try the two-byte opcode first (`8B 0D`, `89 35`:
  read one byte late they decode as `or eax, …`).
- **A line of the wiki's changelog may be taken back by a later one** (the elementals' speed, the Imps'
  hit points): before building on `log`, look for "returning to" and "restored", and compare the tables.

## The art (for the client lanes at M5)

- `HotA.lod` has 265 `P32F` pictures and 25 `D32F` DEFs (32-bit formats SoD has not), and 30 classic DEFs whose frame `size` counts the 32-byte frame header (SoD's does not): `h3-assets` reads none of them yet (`E34-installation.md` §4).

## The harness under HotA (`clients/capture/README.md`, "HotA")

- **Wine 9.0 stops HotA at its start** ("Critical Error. CRASH INFO file was generated", a read
  of address 0 in kernelbase): `HotA.dll` restores a code page with `VirtualProtect(…, NULL)`,
  which Windows fails and Wine dereferences. `xdd.dll` section 11 fixes it in `h3hota.exe` only;
  it loads there because `hota-setup.sh` renames the run copy's `DDRAW.dll` import. A plain
  `wine h3hota.exe` outside the harness still crashes.
- **`binkw32new.dll`** (HotA's newer Bink) must be staged: without it a message box waits at the
  start.
- **HotA's load advances only with the game's clock** (frozen: its bar stands still); after it
  the animations' phase differs from run to run, so the map's live box is masked. HotA's main
  menu animates on HotA's own timer: never shoot it.
- On the adventure map a pointer at (790, 300) scrolls the view east while the clock runs.
