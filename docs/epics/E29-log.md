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

**The fresh review** (the same day; the survey's rules, layouts, ten features and counts against HD's code and the shots): ten findings,
each read again in the code before it was taken. Corrected: the adventure view's shown width (W − 208, not W − 192), what plain HD
has without HD+ (HR-15, HR-17), HR-14's label (the equality is HD's page's; the settled rolls are a network game's), HR-16 read in the code,
HR-5's address (does not carry the claim), HR-3's second half (which hex is shot), HD-57 split between M3 and M4, T2's start. Not taken:
HR-14's and HR-16's wording "has no source" (HD's pages "hd" and "changelog" have both). Verified as right: the other formulas, §6's counts,
the epic against the survey and the user's answers.

*A slip:* `git status` and `git log` were run in the user's repo folder at the start, before the sandbox skill was read; no lock was left.

## M2 T2 — Ours beside HD's (2026-12-29, `client/e29-m2-t2`; the harness alone)

- **Why now:** E24's last task was still being built (its first half merged the same night, its second to come); the user let T2 go first (CLT-Q201, decision 12).
- **Built** (`h3shell.py`; the runbook, "HD"): a recipe at several sizes (`sizes`, points by anchors, `tall:`), `box` (a window's crop, its
  own digest), a map without draws (`map_situation`, `shell/maps/hd.toml`), HD's switchable extras off (`HD_EXTRAS_OFF`), the game's own cursor
  under HD, `drawn` for HD's recipes at 800 × 600. The group `hd` written anew: nine recipes, 32 with their sizes, 161 shots, each the same twice.
- **M1's slip found:** the kept book, system options and puzzle were the Kingdom Overview, which Escape does not close with HD+ off:
  four shots of one digest. Replaced.
- **What it showed** (survey §3.1, HD-81 to HD-84, §3's corrected rows): the scenario screen's own place, at 800 × 600 too; the full
  windows' bar above the hint line on a larger screen; the two-row battle panel comes with the queue alone, so T4's scope shrank; no
  fade as the battle opens on a larger screen (first read as the size's effect on the pictures: an animation 400 ms ahead; both settings
  of `UI.DarkTransitions` at two sizes told the cause). Every formula of §3 but the scenario screen's confirmed to the pixel.
- **Ours:** 15 of the 39 shots at 800 × 600 exact with HD's as they stand (all that HD leaves alone and ours has); the rest is what M2 and M3 build,
  the unbuilt campaigns, and four faults of the map client's play, found by playing the same recipes on the original and told its lane.
  E24's last task, its first half merged that night (#1881), checked the same way: its Kingdom Overview and puzzle map are the original's to the pixel.
- **Two races of the harness closed:** a pointer's move while the map opens or a hero walks can be lost (the hint line differed in one run of two):
  a second move after it; a `step` over the map's fade starts the viewer's play late (the runbook).
- **Not of this task:** 20 in-play recipes of `drawn` are not as recorded on `master` (its own harness too); E24's integrator found the same 20 that
  evening, with their causes (the lane's inbox): T0, before T1.
- **Checks:** the harness's 277 tests; `drawn` of the group `hd` on the merged client, of the others before the merge (as `master`'s own); no client or engine code changed.

*A slip:* `git status` and `git log` were run in the user's repo folder at the start **again**, before the sandbox skill was read; no lock was left.
