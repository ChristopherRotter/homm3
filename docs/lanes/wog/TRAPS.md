# WoG lane — standing traps

Grouped by area. Read the group for the area your task touches; delete a trap when it stops applying, merge duplicates, add a new one under its area (a trap of every lane goes into `docs/HANDOFF.md` or the topic doc).

## The installation

- `D:\Heroes3\HoMM 3 WoG` is **ERA 2.304**, not classic WoG: WoG is the mod `Mods/WoG` (3.9.20) plus `Mods/WoG Scripts`, run by `h3era.exe` and `era.dll`. The other folders in `Mods/` are community mods and out of scope (WOG-Q1); `Mods/list.txt` is the active load order.
- The WoG mod bundles HotA objects (`wog_HotaObjects.pac`, `wog_HotaCreatureBanks.pac`, `Objects_CommonHotaObjectsPack.era`): not WoG content (E34's).
- `EraPlugins/AfterWoG/*.bin.off` and `*.dll.off` are switched off; only the files without `.off` load.
- The installation's `Heroes3.exe` and `Data/H3bitmap.lod` are byte-identical to Complete's (`installation.md` §1): SoD's addresses in `docs/exe/map.toml` apply to `Heroes3.exe`, not to `h3era.exe`. **`h3era.exe` is WoG's `H3WOG.EXE` on SoD 3.2's code** (survey §1.1): read it at H3API's addresses (`docs/exe/h3api.toml`'s `h3api_va`), WoG's own code in its sections from RVA 0x301000.
- **The load order:** the lower a mod is in `Mods/list.txt`, the higher its priority (WoG Scripts' `zsetup01.txt` hides WoG's). Ten community mods in the user's list add ERM scripts or plugins to every game: an observation needs a copy of the installation with the list cut to WoG, Era Erm Framework and WoG Scripts (decision 6: never edit the user's).
- WoG Scripts read option numbers through `!#DC` constants defined in the script, in `9000 wog - consts.erm` and in Era Erm Framework's `9999 era - consts.erm` (`Mods/Era Erm Framework`, copied for that).
- ERA updates itself through Heroes Launcher; check the hashes in the survey's §1 before a reading.

## The documentation

- **`Help/wog features.html` is 3.58f's guide** (byte-identical to its `WoG Features.htm`): ERA's changes are in its `CHANGELOG.md` (the `game bug fixes extended.dll` entries list the plugin's fixes and rule changes release by release) and in the scripts' headers, not in the guide (survey §4).

## The tables

- 3.58f's `zsetup01.txt` does not parse under `h3_formats::text` (an unclosed quote); ERA's does.
- **WoG's tables end a record at CRLF only**: a bare LF belongs to the field (multi-line texts in `zcrexp`, `znpc00`, `zmess00`; two Ability Texts in 3.58f's `crtraits`/`zcrtrait`). `h3_formats::text` ends a record at a bare LF too and splits them: read WoG's tables with `h3_harvest::wog::parse_table` (CRLF only; survey §3.1). 3.58f's `zsetup01.txt` reads only without quoting.
- **The game plays `ZCrTrait.txt`, not `crtraits.txt`** (both builds, every map: survey §3.1); objects come from `ZObjcts.txt` (the generator `ZAObjts.txt`, the editor `ZEObjts.txt`).
- WoG's tables parse with `h3_formats::text`'s rules; compare them with SoD's ignoring whitespace-only fields (WoG adds an empty field to every row of `artevent.txt` and `genrltxt.txt`). `artraits.txt`: the Bow of Seeking's description spills into three one-field records (survey §1.5).

- **A creature's town, level and flags are in the executable**, not in `ZCrTrait.txt` (survey §5.4), and ERA's fixes plugin changes eight records' flags at its start: read both. The table's Attributes column is wrong for 18 of WoG's 25 creatures. **No creature is of level 8**; "8th level" is a town's dwelling.
- A listing of patches or references is cut by `head` without a word: count the lines first (T2b nearly missed two writes of a creature's level).

## The pack (`packs/wog/`)

- Every file is generated: `cargo run -p h3-harvest -- --install original-data/install --wog original-data/wog/era-2.304 --out packs` (all four LODs of `install/Data/` and `Heroes3.exe` staged; it writes SoD's packs too: `git status` must show only `packs/wog/`). `adventure.toml` starts with the hand-written `crates/h3-harvest/src/wog/adventure.toml`; every new creature goes into its `not_random_monsters` (a test holds the two together; WOG-Q10).
- **The engine draws from whole lists:** a creature of a faction and level, an artifact of a class added to the pack is at once in every such draw. For the artifacts that is wanted (decision 24, a difference from ERA): an artifact needs a class that fits and a cost, or the merchants stock what nobody can buy.
- A new file in `packs/wog/` stays out of the server's download by `LEFT_OUT` in `packaging/archive_files.py`; the entry goes when WoG is played.

- **A creature's own number is not its row in the raw table:** `ZCrTrait.txt` has blank rows between its groups; go through `creature_rows_of`.
- `wog.toml` is generated too; its keys are explained at its head (`WOG_HEAD` in `pack.rs`). A new harvested file goes into `Pack::files`: `main.rs` and the original-data check go by it.

- **WoG's own tables are in `.data` past the file's end** (0x7B5000 on): they are empty in the file and filled at the start by the copy table (0x78BFA8 on: source, target, length), the patch table (0x789080 on) and code. Look for a write to an address inside a table too (the Crimson Shield's +2 Defense is one `mov`; the banks' creatures are 41 of them at 0x7013E7).
- **Compare WoG's `Z…` tables with SoD's of the old name** (`zcrbank` with `CrBanks`, `zcrgn1` with `CrGen1`): T1c compared equal names only and missed that WoG changes the Naga Bank.
- **A popup or the guide can tell another rule than the code** (the darkness' radius, the 8th level's "dwelling of level 7"): the code decides, the difference goes into the survey.

## The readers (`h3-harvest`'s `wog` module)

- **The module sits in the battle lane's crate:** the lane's scoped verify builds no package, and `--scope wog --with-original-data` does not run `h3-harvest`'s `original_data` example. Run by hand: `cargo test -p h3-harvest --lib wog`, `cargo clippy -p h3-harvest --all-targets -- -D warnings`, and with ERA's copy staged `cargo run -p h3-harvest --example original_data -- original-data/install` (its WoG line needs `original-data/wog/era-2.304/`, `original-data/install/Data/H3bitmap.lod` and `Heroes3.exe`, nothing else). A change to `lib.rs`, `Cargo.toml` or the example is the battle lane's paths: `cross-lane`.
- **SoD's layer is `H3bitmap.lod` alone**: `H3ab_bmp.lod` holds no table name SoD's lacks. A name in two archives of one mod is refused (their order inside a mod is unknown); loose files are not resolved (the check asserts no loose table at the top of the oracle mods' `Data/`).

## The PC and staging

- The PC's shell (`device_bash`) kills a background job when its call ends: run long steps in the foreground, each under 180 s (hashing the whole installation took about 25 s). Deleting in the PC's folders is off: scratch files go to `original-data/wog/_to_delete/`.
- **WoG 3.58f's parts are RAR archives that `unar` cannot fully read** (checksum and length errors in `main2.wog`, `main4.wog`): use `unrar` (Ubuntu's `unrar` package; `unrar t` tests them intact). Stage `original-data/wog/3.58f/package/` (14 files, one call; `package.sha256` beside) and unpack each part into its own folder.
- `D:\Heroes3\HoMM 3 WoG 358f` (the user's Complete copy with the 3.58f package) is read-only like the other installations (decision 6).
- **3.58f's tables come from `main1` to `main5`** (`main5`, the optional music part, carries `ZCmpMus.txt`). T1c's listings and scratch tools are one tar on the PC, `original-data/wog/listings/t1c-listings.tar` (untar in the sandbox's `original-data/wog/`).
- Stage the copy as two tars, one call each: `original-data/wog/era-2.304.tar` (528 files, 120 MB) and `era-2.304-extra.tar` (Era Erm Framework, WoG Fix Lite); untar both in the sandbox's `original-data/wog/`. SoD's tables: `extracted.tar`. Check against `docs/rules/surveys/E35-wog-era-2.304-files.tsv`.

## Reading the executables

- **Write the 3.2 base's addresses as `S:` + six digits** (`S:47ABC0`): `check-exe-map` reads every `0x` + six digits as a GOG `Heroes3.exe` address and fails on one its map does not cover. WoG's own sections (from 0x701000) are past the GOG image and keep `0x`.
- **3.58f's WoG functions carry their source file:** the tracing call at their start (`pushal; push 0; push id; mov ecx, 0x285F0B8; call 0x703E40; popal`) passes `file × 10⁶ + line`, the released source's file numbers (`GrayFace/wog`'s `T1`: 1 `erm.cpp`, 2 `herospec.cpp`, 4 `common.cpp`, 6 `monsters.cpp`, 12 `npc.cpp`, 15 `crexpo.cpp`, …). ERA nop'd the tracing: match its functions through 3.58f's (`listings/code/code-match.tsv`).
- **The released source reads fastest:** `git clone https://github.com/GrayFace/wog` into `/tmp` (outside the repo; facts only, decision 7; CP1251), `T1/npc.cpp`, `crexpo.cpp`, `Monsters.cpp`; a function's line in `listings/code/code-match.tsv` (`file × 10⁶ + line`) is within a few lines of its. It is 3.59 alpha: take every value from ERA's executable at the matched address.
- **Three layers can change a WoG function under ERA:** `h3era.exe` itself, the hooks of `game bug fixes extended.dll` (names and addresses in `Mods/WoG/DebugMaps/*.dbgmap`: address, length, name) and `era.dll` (the regeneration is there, not in WoG's code). A popup text that disagrees with the code points to one of the last two.
- **WoG's hooks are tables in its own `.data`** (3.58f 0x782B90, ERA 0x789080: SoD call site, original target, WoG function; the data patches after them), installed at run time: SoD's `.text` is byte-equal in both builds, so a hook is never visible as a patched call in the file. The WoGify options are one array (3.58f 0x830818, ERA 0x2771920).

