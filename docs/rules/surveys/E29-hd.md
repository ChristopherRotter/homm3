# E29 — Plain HD 5.8: what it changes (M1 T1)

Date: 2026-12-29. Scope: E29 M1 T1 (`docs/epics/E29-hd-mod.md`): every feature of baratorch's HD mod 5.8 on
the plain SoD game, classed and placed; §3 the layouts; §4 the rules it changes. Left out: simultaneous turns,
the timers, the Tournament Rules and the PvP options (E33's survey, `E33-hd-multiplayer.md`), HD's online
lobby (not built, E29 decision 1). Input, not rules (`README.md`).

## 0. Sources, labels and how to read this

HD's files come from the user's HotA installation (`D:\Heroes3\HoMM 3 HotA`, read-only), packed into
`original-data/hd/hd-5.8.0.tar` (44 MB: `HD_*.dll`, `HW_*.dll`, `_HD3_.dll`, `h3alloc.dll`, `patcher_x86.dll`,
`HD_Launcher.exe`, `_HD3_Data` without its updates, HotA's fixed files and the Russian pack, `Data/hd_*.p32`).
Nothing of HD's is committed: sizes, hashes, addresses, our names and findings in our own words.

| File | Bytes | SHA-256 |
|---|---:|---|
| `_HD3_.dll` (the core: start, resolution, renderers) | 280 576 | `7e957f044f682dbaf99ab2b1540455e1259b9f59c89072a3c9f11850cbe31161` |
| `HD_SOD.dll` (plain HD's adapter: nearly everything below) | 1 451 520 | `8b88e3526e1b37c8e2d92c5a549f0a683c8316caad40c270631f93618530d882` |
| `HW_SOD.dll` (the tournament mod inside HD+: E33) | 305 664 | `91bafa1754ab053adb8ee4596c5dd4c129f09bccb375f54f45413a79b4243d3e` |
| `HD_LauncherNative.dll` | 922 112 | `0f193180ea10f0070f14b5f65f6c8bf6498816d984e7e0ce5247a044dff2f0ec` |
| `patcher_x86.dll` | 493 568 | `5ca09f5bbcd5aee9e78cb74e2378638be1ac94307336287cdec43dc1db9c554e` |
| `h3alloc.dll` | 227 840 | `ea86d2b5134dcbb8d63a22a3ba9fcfdb875393c57b34298484c6e884034f6ab3` |
| `_HD3_Data/Heroes3.exe` (§1) | 2 826 240 | first 16 digits `60f0df04927e17df` |

- **Labels:** *read* (HD's code), *seen* (HD under Wine: the harness's group `hd`, and by hand with HD+ on), *site* (HD's own pages,
  sites.google.com/site/heroes3hd/eng: functionality, hd, tweaks, graphics, original-game-bug-fixing, changelog;
  retrieved 2026-12-29, their copies of October 2026), *inferred*, *open*.
- **Addresses:** eight digits HD's; six digits the GOG `Heroes3.exe`'s (`docs/exe/map.toml`) unless said.
- **Every place HD changes is listed.** HD keeps a list of its hooks and patches; its crash handler writes it
  out. `docs/lanes/client/tools/hd/hd_places.py` names the places by our map, ties them to HD's options and finds
  each hook's handler in the running game; `E29-hd-places.tsv` has them per function of ours: **2 355
  changes at 2 179 places in 723 functions** (HD+ on). A lane asks there whether HD touches a function it reads.

| HD's module | Changes | What it holds |
|---|---:|---|
| `HD.SoD` | 1 539 | the layouts, the fixes of crashes and pictures, most interface extras |
| `HD.TE` | 271 | the rest of the extras: shortened messages, scenario folders, timer shown, daily save |
| `HD+` | 250 | the HD+ option: gameplay fixes, replayable quick combat, the network's part |
| `HW` | 214 | the Tournament Rules and PvP options (E33) |
| `HD`, `HD.Af`, `HD.Suits`, `HD.scx2` | 81 | the core, the map's autofix, the costumes, the scaler |

## 1. How plain HD runs

- **Plain HD does not run the GOG executable** (read, launcher 0x10005D0B, 0x100091D3; seen). The launcher
  takes the chosen `Heroes3.exe` only if its section sizes are SoD 3.2's; for any other it starts HD's own
  `_HD3_Data\Heroes3.exe`, a copy of SoD 3.2. So on the user's Complete (4.0) the code that plays is 3.2's.
  The two builds are the same source: 7 326 of 3.2's 7 743 functions are the same code (the hota lane's `xmap.py`),
  378 more pair up. What E29's decision 2 calls the reference is therefore 3.2 plus HD.
  *For the experiments' records:* a batch noted as "SoD 4.0 Complete, plain HD" or "through the HD Mod launcher"
  most likely ran 3.2 too (*inferred*: the same launcher check, versions 5.6 to 5.8), and with HD+ on also
  §4's fixes. No result is known to depend on it.
- **The start** (read): the launcher renames the process's import `Mss32.dll` to `_HD3_.dll` in memory and passes the
  pack's name as the argument (`<#com_en>`); the core reads `_HD3_Data/Compability/<pack>/Pack.ini`, then
  `Settings/sod.ini` over `#default#sod.ini`, loads the adapter, and HD+'s and the tournament module with `<HD+>` on.
- **Settings:** the game's registry values live in the same ini. HD+ keeps its own quick combat switch
  (`HD.QuickCombat`, 1 when missing) and does not read the game's.
- **HD+ is on in HD's defaults and off in the user's `sod.ini`** (2026-12-23). The scenario screen's "PvP options"
  and "More Options" and §4's fixes exist only with it.
- Many options of HD 3.8 (the site's "Tweaks" lists about 112) have no ini key any more: always on in 5.8.

## 2. The features

**Class:** L layout · X interface extra · R rules toggle · A corrected asset · G graphics (E32) · S E33's ·
N not built (why, in the row). **Lane:** C client (battle, shell), M map-client (the adventure screen and what
opens from it), B both (one piece of the foundation, then each its screens). **Switch:** the ini key and its
default; "always" without one; "HD+" with that option. An extra is "always" in HD and becomes an option of ours, off
reproducing the original (epic, M3). **Art:** HD's file names; "ours" is what the client draws without HD
(decision 3).

### 2.1 Layouts (details: §3)

| Id | What | Switch | Class | Lane | Art | Source |
|---|---|---|---|---|---|---|
| HD-1 | The resolution, any from 800 × 600 to 4000 × 4000; the window scales it | `Graphics.Resolution` | L | B | none | read, seen, site |
| HD-2 | The full-screen screens (menus, scenario, campaign, loading, scores, credits, clips) centred at 800 × 600 in a frame on dark leather | always | L | C | `hd_fr_*`; ours: a tiled leather of the original's and a line frame | seen |
| HD-3 | The adventure screen grown: the view, its frame, the resource bar, the date at the right | always | L | M | `advmap_*`, `aresbar*`; ours: the original's frame cut and tiled | read, seen |
| HD-4 | From 664 lines on: 8 heroes (5) and 7 towns (5) in the lists, the buttons in two columns | always | L | M | `advmap_ru*`, `radar_*`; ours: the original's lists and frame repeated | read, seen |
| HD-5 | The view of the world over the whole grown view | always | L | M | `HD_VWrld` | read, seen |
| HD-6 | The puzzle's and the digging spells' view offset for the grown view | always | L | M | `HD_Puzzl` | read |
| HD-7 | Dialogs and window screens (hero, kingdom, options) centred on the whole screen with a shadow | always | L | M | none | seen |
| HD-8 | The town screen a framed 800 × 600 window over the darkened map | always; the fades `UI.DarkTransitions` 1 | L | M | none | seen |
| HD-9 | The Thieves' Guild moved up and left of its town | always | L | M | none | read, seen |
| HD-10 | The battle a framed window over the darkened map | always | L | C | none | seen |
| HD-11 | From 664 lines on: a line for hints under the battle's panel; the panel in two rows with the queue alone (§3) | always | L | C | `icm00*q`, `icm01*qe`; ours: the original's buttons, a drawn line | read, seen |
| HD-12 | Fades, dissolves and saved screen parts over the whole screen | always | L | B | none | read |
| HD-13 | Dimension Door and Scuttle Boat keep the original's reach in the larger view | always | L | M | none | read |
| HD-81 | The full windows over the map (town, kingdom, Thieves' Guild) with the resource bar above the hint line and without the date, which the bar below them shows | larger than 800 × 600 | L | M | none | seen (M2 T2) |

### 2.2 Interface extras: the adventure screen and what opens from it

| Id | What | Switch | Class | Lane | Art | Source |
|---|---|---|---|---|---|---|
| HD-14 | Buttons beside the lists for the view of the world, the puzzle, the dig and the replayed turn | always, from 664 lines | X | M | `iam_view`, `iam_puz`, `iam_dig`, `iam_turn`; ours: drawn | seen |
| HD-15 | The quick menu (F5, middle button): market, Thieves' Guild, quick combat, Dimension Door's box, the grid, the own turn replayed | always | X | M | `ddb`, `default`, `repmt`; ours: drawn | seen, site |
| HD-16 | The map's grid | the quick menu; kept over a restart under HotA only (`UI.AdvMgr.Grid`) | X | M | `mapgrid`; ours: lines | seen, read |
| HD-17 | Dimension Door's reach as a rectangle (R in the spell) | the quick menu | X | M | none | read, site |
| HD-18 | The own turn replayed | the quick menu, HD-14's button | X | M | none | read, site |
| HD-19 | Movement points as numbers (the hint line over a portrait, a right press on its bar) | always | X | M | none | seen |
| HD-20 | The lists: the wheel scrolls, Alt+click moves an entry to the top | always | X | M | none | read, site |
| HD-21 | The map dragged with the middle or right button | `UI.AdvMgr.DragMap` 1 | X | M | none | read, site |
| HD-22 | 94 messages of 43 visits (and the purchase question of dwellings above level 1) told in the hint line instead of a window | `UI.AdvMgr.SkipMapMsgs` 1, a box in the System Options | X | M | none | read, seen |
| HD-23 | A dig asked first | always | X | M | none | read |
| HD-24 | The quest log rebuilt: days left, a click shows the place on the map | always | X | M | `QuesLoFr` | read, site |
| HD-25 | Hints that tell more: the skills of a visited University, an artifact's description | always | X | M | none | read, site |
| HD-26 | Quick army management: Shift, Ctrl, Alt with a click split, gather, transfer, dismiss (the info panel, hero, exchange, town, garrison) | always; `UI.QuickArmyManagementMode` 0 | X | M | none | read, site |
| HD-27 | Keys: B market, G Thieves' Guild, F10 exchange of armies, Space swaps a town's heroes | always; `UI.Town.SpaceAsEnter` 0 | X | M | none | seen, site |
| HD-28 | Costumes: nine sets of artifacts saved (Ctrl+1 to 9) and put on (1 to 9; 0 undoes) | always | X | M | none | read, site |
| HD-29 | The backpack window, from the hero and the exchange screen | always | X | M | `BkPack`, `bckpck`; ours: the original's slots | seen, site |
| HD-30 | Artifacts moved by one click with Alt, Ctrl or Shift | always | X | M | none | site |
| HD-31 | The exchange screen enlarged to 800 × 624 with 14 buttons a stack, 6 for armies and artifacts, 2 to leave as the other hero | always, from 664 lines (below, its small form) | X | M | `trade3`, `TRADE626`, `Sw*`; ours: the original's screen with drawn buttons | read, seen |
| HD-32 | The spell book with 24 spells a spread | always | X | M | `SpelBk2`; ours: the original's book widened | read, seen |
| HD-33 | The spell's picture on a Spell Scroll | always | X | B | made from the original's | read, site |
| HD-34 | The Town Portal's list: town pictures, order, occupied towns, a question before the jump | always | X | M | `HD_TP*`, `tp_sel` | read, site |
| HD-35 | The town's row of creatures shows those for hire, not the growth | `UI.Ext.TownMgr.AvailableInsteadGrowth` 1 | X | M | none | seen |
| HD-36 | Recruit All (the fort's icon), one type (its picture) | always | X | M | `BuyAllBk`; ours: the recruit window's | seen |
| HD-37 | The recruit window opens at the most or at 1; the button toggles | `UI.RecruitDlg.AutoSet` 1, `.Max` 0 | X | M | none | read, site |
| HD-38 | The wheel over the town screen's list; the chat's button on the adventure screen (HD+) and the chat in the town screen | always | X | M | `chat*` | read, site |
| HD-39 | The level-up window: a double click takes a skill, a press on the portrait opens the hero's screen | always | X | M | none | read, site |
| HD-40 | A message's picture taken by a double click | always | X | M | none | read, site |
| HD-41 | The Artifact Merchants' window: the wheel, the selection kept after a sale | always | X | M | `artslot` | read |
| HD-42 | The turn's time always shown as MM:SS | always | X | M | none | read, site |
| HD-43 | The Kingdom Overview: the multiple dwellings' pictures corrected | always | A | M | none | read |
| HD-44 | Combination artifacts put together and taken apart in the backpack | always | X | M | none | site |
| HD-82 | The hero screen: the specialty's name set closer under its title, so that a name of two lines fits | always | A | M | none | seen (M2 T2) |

### 2.3 Interface extras: the battle

| Id | What | Switch | Class | Lane | Art | Source |
|---|---|---|---|---|---|---|
| HD-45 | The creature queue in the panel, the coming rounds (Z, the combat options) | `UI.Battle.Queue` 1 | X | C | `hdq_*`; ours: the original's small portraits | seen |
| HD-46 | The log apart from the hint line; the whole log in a window (H, a click), the wheel | always, from 664 lines | X | C | `CombaLog` | seen, site |
| HD-47 | The heroes' windows beside the field kept open (I), where the width allows | `UI.Battle.ShowAlwaysHeroInfo` 1 | X | C | none | read, site |
| HD-48 | The cursor's shade on every hex the stack will stand on | always | X | C | none | read, site |
| HD-49 | A stack's reach on hover: Shift against the others, Ctrl its own; without a key by option | `UI.Battle.HighlightOnHover` 0 | X | C | none | read, site |
| HD-50 | A white shade on the lava field | `UI.Battle.Highlight.Lava.White` 1 | X | C | `CCNSSh2` | read |
| HD-51 | Q finishes the battle without animation, asked first | always | X | C | none | read, site |
| HD-52 | Auto Combat asked first; a hero's spell that harms every creature asked first | always | X | C | none | read |
| HD-53 | The tactics phase: a stack chosen by a click | always | X | C | none | site |
| HD-54 | Load, Restart, Main Menu in the combat options; L loads | always | X | C | `ComOpB2` | read, site |

### 2.4 Interface extras: the shell, files, keys

| Id | What | Switch | Class | Lane | Art | Source |
|---|---|---|---|---|---|---|
| HD-55 | The scenario list and the load and save windows with folders, the file's date | `UI.Ext.ScenarioMgr.Folders` 1 | X | C | `FM_Dir*` | seen, read |
| HD-56 | Towns and heroes chosen from a picture list; a starting hero's skills, army, spell in its popup; a right press shows the file's name | always | X | C | `HStInf` | read, site |
| HD-57 | The random map's setup rebuilt: template, one row of players, teams set, the roads' kinds; the last settings kept | always | X | C | `TM_RANMA`, `RmgTTBk`, `TeamPlSl` | seen |
| HD-58 | A random map made anew or restarted from the options | always | X | C | none | site |
| HD-59 | The System Options from the main menu (F5, middle button) | always | X | C | none | read, site |
| HD-60 | The way back to the main menu asked first; no restart without the map's file | always | X | C | none | read |
| HD-61 | Every list and scroll bar by the wheel | always | X | B | none | read, site |
| HD-62 | Text fields: every keyboard layout, copy and paste | always | X | B | none | read, site |
| HD-63 | Space (and by option Caps Lock) as Enter | `UI.SpaceAsEnter` 1, `UI.CapsAsEnter` 0 | X | B | none | read |
| HD-84 | The scenario screen opens at Expert, the original at Normal (whether it keeps the last choice: *open*) | always | X | C | none | seen (M2 T2) |
| HD-64 | A save each day in the scenario's folder; a save before each battle | `Misc.TournamentSaver` 1, `Misc.BattleSaver` 1 | X | M | none | read |

### 2.5 Assets, graphics, and what is not built

| Id | What | Switch | Class | Lane | Why, where |
|---|---|---|---|---|---|
| HD-65 | `Fix.Cosmetic`: 32 corrected sprites, pictures and sounds of the original's | always | A | B | compared with our asset fixes (`CLT-QUIRK`), each the user's choice |
| HD-66 | Letters with a negative left edge drawn whole; a highlight kept over a line break | always | A | B | the same |
| HD-67 | Seven renderers, 16- and 32-bit, and the scaling filters (Linear, Hermite, Cubic, Lanczos, BSA, FSR and their sharper forms) | `Graphics.*` | G | C | E32: its decision 8 covers scaling by one filter; HD's list says which others exist. **HD's 32-bit modes draw in full colour** (seen: 139 647 colours in the menu), its 16-bit ones as the original |
| HD-68 | The hero's walk and the scrolling at a higher frame rate | `UI.AdvMgr.HigherFPS` 2 | G | M | E32 |
| HD-69 | The system's mouse cursor | `Graphics.SystemCursors` 1 | G | C | E32 |
| HD-70 | Sounds that do not hold the game up | always | X | C | built: `wait_for_sounds` (E24 M6 T9); its place in the options is left (the client queue) |
| HD-71 | The timer kinds, the Tournament Rules, the PvP options, simultaneous turns | HD+ | S | M | E33 |
| HD-72 | Protected saves and maps (every player's password) | HD+ | N | C | the server holds the game (ADR-0004) |
| HD-73 | The online lobby | always | N | C | decision 1 |
| HD-74 | Crashes of the original (rumours, over 5 000 maps, the generator, a random hero's army, a replayed turn, the first start, text files, sprites' frames) | always | N | B | none exists in the engine or client |
| HD-75 | The map's autofix (`HD.Af`: double heroes, grey towns, ghosts) | HD+ | N | M | repairs a corrupted state ours cannot reach |
| HD-83 | A mark of 4 × 4 pixels at the main menu's left edge (0, 370), one colour; what for: *open* | always | N | C | nothing a player reads |
| HD-76 | No disc, several games at once, the settings in a file, less processor use, newer sound libraries, 44 kHz music, the disk's free space | several | N | B | the client's own way already |

### 2.6 HD's features under HotA only (E29 decision 7)

None depends on HotA's content, so all four are E29's, as options of the SoD game.

| Id | What | Switch | Class | Lane |
|---|---|---|---|---|
| HD-77 | Health bars in battle | `UI.Battle.HpBar` | X | C |
| HD-78 | The grid kept over a restart (HD-16 itself is in plain HD) | `UI.AdvMgr.Grid` | X | M |
| HD-79 | The delay of the town's information | `UI.Town.InfoTime` | X | M |
| HD-80 | The Scholar's messages skipped | `UI.AdvMgr.SkipMapMsgs.Shcolar` | X | M |

## 3. The layouts

W × H is the resolution. Formulas *read* in `_HD3_.dll` 0x1000FE80 to 0x10010C00 and checked against the screens at
800 × 600, 1024 × 768, 1180 × 664 and 1920 × 1080 (*seen*; to the pixel since M2 T2). At 800 × 600 every one but the scenario
screen's gives the original's place; what HD draws otherwise at any size: §3.1.

| What | Rule | 1024 × 768 |
|---|---|---|
| The adventure view | drawn (W − 192) × (H − 56) pixels from (0, 8), shown between the frame's sides: (W − 208) × (H − 56) at (8, 8) (the original's 608 × 544 and 592 × 544); the side panel at W − 192 | 832 × 712, shown 816 × 712 |
| Its tiles | ⌈(W − 192) / 32⌉ columns, ⌈(H − 56) / 32⌉ + 1 rows | 26 × 24 |
| The tile under the hero | column ⌈c / 2⌉ − 1 of the c columns above; row ⌈r / 2⌉ − 1 of the r = ⌊(H − 56) / 32⌋ whole rows (the original's 9 and 8) | 12, 10 |
| Centred windows | ((W − 800) / 2, (H − 600) / 2) added to the original's place; a frame line 3 pixels outside | (112, 84) |
| The scenario screen | its panels 15 right of the centred place, its background picture 26 right and 21 down, in an 800 × 600 window with the main menu behind it at the edges; **at 800 × 600 too** | panels (127, 84) |
| The battle, from 664 lines | 20 above the centred place; the field first, then with the queue (HD-45) the two-row panel and the hint line, 800 × 639; **without it the original's one row and the hint line under it, 800 × 622** | (112, 64) |
| The exchange screen, from 664 lines | 800 × 624, centred | (112, 72) |
| The Thieves' Guild | the centred place less (W / 32, H / 32), kept 4 pixels inside the screen | (80, 60) |
| The puzzle's window and view | shifted by 32 × (column − 9), 32 × (row − 8) of the hero's tile | (96, 64) |
| Dimension Door's reach | the original view's: the bounds are the hero's column − 10 and + 10, its row − 9 and + 10, all excluded (*inferred*) | the same |

- **One threshold: 664 lines.** Below it HD turns off the long lists (HD-4), the two-row battle panel (HD-11, with it the
  queue and the hint line) and the large exchange screen (HD-31). The width has none but HD-47's room beside the field.
- The dialogs over the adventure screen centre on the whole screen, not on the view.
- The map behind the town and the battle is darkened, not hidden: the client draws it once and dims it.
- **The battle opens without the original's fade** on a screen larger than 800 × 600 (M2 T2: whatever `UI.DarkTransitions` says; at
  800 × 600 it says whether HD fades), so its first frame and every animation after it come 400 ms sooner.
- **A window HD only moves is the same at every size** (M2 T2: the boxes of the group `hd` have one digest at the three larger sizes).
- **What the client's layouts need** (epic, M2): an origin per screen instead of the fixed 0, 0; the battlefield's viewport
  (`lanes/client/NOTES.md`, "Options and layouts"); the adventure view's size as a value; pieces that repeat
  (frame, resource bar, lists); a second battle panel and a second side panel, chosen by the height.

### 3.1 What HD draws otherwise at any size (M2 T2)

The group's recipes on our map at 800 × 600, HD (its extras with a switch off) against the original, to the pixel, by box:

| Where | What | Entry, task |
|---|---|---|
| Main menu, New Game's, high scores, campaigns, Thieves' Guild, kingdom, the battle's field | nothing but the 4 × 4 mark | HD-83 |
| Credits | one pixel of a letter | HD-66 (M3) |
| Scenario screen, its list, the advanced options | the place (above); the list's file date; the random map's setup rebuilt | T3; HD-55, HD-57 (M3) |
| Adventure screen | the frame's outer lines and the two bars from HD's own pictures, the resources' icons redrawn; the frame's gems as they were (17 484 pixels in all) | HD-3's art (T5, T7) |
| Minimap | the view's dashed box one tile taller: HD counts the row cut off at the bottom | T5 |
| View of the world | the two bars; the minimap's box | T5 |
| Puzzle | a frame of its own without the corners' gems, its side panel 9 pixels higher; the pieces the same | HD-6 (T5) |
| Town | the resource bar's icons (from the larger sizes on also HD-81) | T6, T7 |
| Hero screen | three buttons without texts for two with; the specialty; the banner a pixel right and down, redrawn | HD-29, HD-82, HD-65 (M3) |
| System options | "Show object messages" for "Spell Book Animation"; the chosen speed's picture in gold | HD-22, HD-65 (M3) |
| Spell book | the wide one, 800 × 600 | HD-32 (M3) |
| Exchange screen | the small form of the enlarged one | HD-31 (T6 the small form, M3) |
| Battle's panel | the original's, a pixel right and a pixel up | T4 |

- **Ours beside the original** on the same recipes: the same to the pixel in every window but for four faults, told the map-client lane
  (`lanes/map-client/QUEUE.md`, 2026-12-29); so what the table lists is HD's.
- **Not the size's:** the level button of the view of the world, which the original shows on a map of one level by a field it never wrote
  (MCL-Q248), is hidden in HD as in ours.

## 4. The rules HD+ changes

With HD+ on only, but for HR-15, HR-17 and HR-18, which plain HD has whatever HD+ is (the user plays with it off; E29's decision 8 takes that as the reference); read from the
handlers and patches. **Most confirm what the ledger already holds**: a second
source for those entries. E33's (the timers' part, simultaneous turns) are left out.

| Id | HD+'s change | At | The engine | Left for E29 |
|---|---|---|---|---|
| HR-1 | A clone's place never counts the original's hexes free | 0x5A6C70 | BAT-QUIRK-7 (flag), -8 (fixed) | nothing |
| HR-2 | A berserk stack's walk ends beside any hex of its target | 0x4222C0 | BAT-QUIRK-24 (flag) | nothing |
| HR-3 | A berserk shooter's target: the distance to the nearer hex of a two-hex stack, both ways; which of the two is then shot at: the nearer, a draw between equal ones | 0x445490, 0x4457DD | the front hexes (BAT-Q73) | a third reading for BAT-Q73: battle lane |
| HR-4 | A winner whose raised creatures are all that is left keeps one (site, 5.2 R76) | 0x4774E2 | BAT-QUIRK-6 (fixed) | nothing |
| HR-5 | A Pit Lord's raise with no record free: refused (site, 5.2 R86; not found in the code, whose hook at 0x5A7390 stops the sounds only) | *open* | BAT-QUIRK-12 (fixed) | nothing |
| HR-6 | No split window where the army is one creature | 0x449E90 | ADV-QUIRK-73 (fixed), ADV-QUIRK-20 (the bounds kept) | nothing |
| HR-7 | The Artifact Merchants' price is the shown artifact's | 0x5ECDE7 | TWN-QUIRK-18, -20 (fixed) | nothing |
| HR-8 | An RoE map's Witch Hut and a generated one offer every skill but Navigation, Leadership and Necromancy | 0x5034BD, 0x534141 | ADV-QUIRK-21, RMG-QUIRK-16 (flags) | HD+ leaves out Navigation too, the flags' fixed side does not: a difference to know, no new flag |
| HR-9 | Hints, popups, panels and markets tell the looking player's facts, not the current player's | 23 patches | Q-0002: each viewer sees its own projection | nothing |
| HR-10 | The computer's quick battle gives the loser's artifacts to the winner | 0x426FA1 | AI-QUIRK-7's survey note: not reproduced | nothing; confirms the reading |
| HR-11 | The computer's values: no cap of 3 on a gain of luck or morale, no negative stack value, a split of 0 is 1 | 0x5285B5, 0x527D97, 0x42C830, 0x42DDA1 | AI-QUIRK-1, -4 (one flag for every slip) | nothing |
| HR-12 | A new game forgets which kinds of objects were visited; the hint's mark of a University is the building's own | 0x4BF1A0, 0x4AA5BC | the state is new, the marks per object (ADV-QUIRK-27) | nothing |
| HR-13 | **Quick combat replayed:** its result window has Cancel, and the battle is then fought on the screen; without limit in a single game | 0x4AD470, 0x477924, 0x4702D0 | no such choice | **a toggle:** adventure lane (the battle's start held until the result is taken), server, map-client |
| HR-14 | **Quick combat equals Auto Combat without spells** (site, page "hd"): with the replay on, a human's hero is not cast for (read). In a network game only (0x69954C), the rolls follow from the battle's state, cosmetic draws apart (read) | 0x422DA0; 0x50B230, 0x478EE3, 0x462A20 | both sides by the policy, streams of its own; whether the two agree is not tested | **a check**, then perhaps a toggle: battle and ai lanes |
| HR-15 | **A hero invited in the Tavern** (single game): the next offer is the chosen one | `UI.Tavern.InviteHero` 0, HD+ or not; 0x4C86F1 | no such choice | **a toggle:** town lane |
| HR-16 | **The Castle Gate reaches allied Infernos** that have the building (read: the list of 0x0103D500, with HD+ on; site, 5.0 RC16); one's own hero in an ally's town is led by oneself when it is attacked (site, the same) | 0x5D84A0 | TWN-QUIRK-29, -39 speak of the visitor; the target towns are the owner's | **a toggle:** town lane; the battle's side to check |
| HR-17 | **Templates from a folder** (59 come with HD) and the roads' kinds chosen, HD+ or not: the chosen folder's `rmg.txt` read for the original's | 0x579CE0 (the setup, 0x010EB260), 0x010DCD80; the hooks in 0x537FF0 are the tournament module's | `h3-rmg` reads the pack's templates; the roads by the template | **a toggle:** rmg lane |
| HR-18 | The generator's prison never holds a player's starting hero (always on) | 0x54B100 | to check against `h3-rmg` | rmg lane |

*Open* (read, effect not settled, none in a rule's path we know): the adventure pathfinder skips its Summon Boat branch
for the computer (0x56B54D), the generator's zone layout draws again nine times in ten (0x53BF8F), a tile's object
refresh ends early (0x5057C5), a battle path's bound (0x4B37CF), the stack window's first lines (0x5F344A).

## 5. HD's art

`_HD3_Data/Common` has 134 pictures (`.bmp`) and 50 sprites (`.def`), `Fix.Cosmetic` 32 files more, 19 MB in all; `Data/`
two (`hd_crown.p32`, `hd_wrench.p32`, *inferred* the lobby's). The names in §2 are those `HD_SOD.dll` asks for; others in the
folder serve HotA, WoG, the lobby or the tournament. The `.def` sprites the client reads already, the pictures not yet. With
an HD installation configured the client reads them from there; without one it draws the "ours" of §2 (decision 3).

## 6. The count

| Class | client | map-client | both | all |
|---|---:|---:|---:|---:|
| L layouts | 3 | 9 | 2 | 14 |
| X extras | 19 | 33 | 4 | 56 |
| A assets | 0 | 2 | 2 | 4 |
| G graphics (E32) | 2 | 1 | 0 | 3 |
| S E33's | 0 | 1 | 0 | 1 |
| N not built | 3 | 1 | 2 | 6 |
| **to build (L, X, A)** | **22** | **44** | **8** | **74** |
| all | 27 | 47 | 10 | 84 |

- HD-81 to HD-84 came with M2 T2; decision 9's count was the 80 before them.
- HD-70 counts as to build for its place in the options alone; its behaviour is built (`wait_for_sounds`).
- **The shares are not equal by number, nearly by weight:** the map-client lane has twice the entries, but the client lane has the foundation
  (HD-1, HD-12, the origins), the battle's second panel and the shell's rebuilt scenario and random map screens.
- **Rules:** 18 entries, 11 of them settled in the engine; seven leave work or a check: battle (HR-3, HR-14), adventure (HR-13),
  town (HR-15, HR-16), rmg (HR-17, HR-18). **The user (2026-12-29, CLT-Q200): HR-13, HR-15, HR-16 and HR-17 become options.**

## 7. What the epic had differently

- Decision 2's "`Heroes3.exe` with HD" is SoD 3.2 with HD (§1).
- The map's grid is in plain HD too (HD-16); HotA's mode only remembers it.
- "Fix gameplay bugs" and "Start timer after pressing OK" are texts without a box in 5.8: HD+ has both on, the
  second with the Casual timer (E33).
