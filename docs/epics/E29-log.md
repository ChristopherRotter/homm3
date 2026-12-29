# E29 — Log

One entry per task, the newest last. The epic: `E29-hd-mod.md`; closed milestones: `E29-archive.md`.

## M1 T1 — The survey (2026-12-29, `client/e29-m1`)

- **How:** HD's DLLs decompiled with Ghidra by E33's way (`docs/lanes/adventure/tools/hd/`), HD run under Wine, HD's own pages. The
  find that made it whole: HD's patcher lists every hook and patch it placed, and HD's crash handler writes that list
  (`patcher_x86 dump.txt`). `docs/lanes/client/tools/hd/hd_places.py` ties the 2 355 entries to our function names (through the hota
  lane's map of SoD 3.2 onto the GOG build), to HD's options (the installer's code between two option names) and to the handlers
  (read from the running game, since HD+ computes its targets at load). The list lies on the user's computer:
  `original-data/hd/patches.txt`, beside `hd-5.8.0.tar`.
- **What it changed:** the reference is SoD 3.2 (survey §1); the grid is in plain HD; one threshold, 664 lines, decides the lists,
  the battle's panel and the exchange screen.
- **Not settled** (survey §4, *open*): five patches of HD+ whose effect no reading explained.

## M1 T2 — Plain HD in the harness (2026-12-29, `client/e29-m1`)

- `hd-setup.sh`, `H3_SIZE`, the group `hd`: seven recipes, 23 shots at 1024 × 768, one per class of screen, each identical twice.
- **Three walls:** Wine 9's `VirtualProtect` with a NULL (HotA's wall; HD's core starts earlier, so `VERSION.dll`'s import is renamed as
  well); the pack's name on the command line (`<#com_en>`), without which HD asks for its launcher; HD+'s own quick combat switch
  `HD.QuickCombat`, on when missing.
- **A race found and closed:** the battle's shot differed in one run of six (the walk and the load ran while the clock was
  stepped); with `wait` steps twelve runs were the same.
- The original's side checked after the harness's change: `harness-check.toml` passes, the group `menus` as kept (94 shots).

## M1 T3 — The checkpoint (2026-12-29, CLT-Q200)

Four questions, the user's answers decisions 8 to 11 of the epic. After it the group `hd` was recorded again with HD+ off.
