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

## The tables

- 3.58f's `zsetup01.txt` does not parse under `h3_formats::text` (an unclosed quote); ERA's does.
- WoG's tables parse with `h3_formats::text`'s rules; compare them with SoD's ignoring whitespace-only fields (WoG adds an empty field to every row of `artevent.txt` and `genrltxt.txt`). `artraits.txt`: the Bow of Seeking's description spills into three one-field records (survey §1.5).

## The PC and staging

- The PC's shell (`device_bash`) kills a background job when its call ends: run long steps in the foreground, each under 180 s (hashing the whole installation took about 25 s). Deleting in the PC's folders is off: scratch files go to `original-data/wog/_to_delete/`.
- **WoG 3.58f's parts are RAR archives that `unar` cannot fully read** (checksum and length errors in `main2.wog`, `main4.wog`): use `unrar` (Ubuntu's `unrar` package; `unrar t` tests them intact). Stage `original-data/wog/3.58f/package/` (14 files, one call; `package.sha256` beside) and unpack each part into its own folder.
- `D:\Heroes3\HoMM 3 WoG 358f` (the user's Complete copy with the 3.58f package) is read-only like the other installations (decision 6).
- Stage the copy as two tars, one call each: `original-data/wog/era-2.304.tar` (528 files, 120 MB) and `era-2.304-extra.tar` (Era Erm Framework, WoG Fix Lite); untar both in the sandbox's `original-data/wog/`. SoD's tables: `extracted.tar`. Check against `docs/rules/surveys/E35-wog-era-2.304-files.tsv`.
