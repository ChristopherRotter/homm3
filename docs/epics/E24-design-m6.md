# E24 design notes, M6

Working detail of E24 M6 (the hero's screens; the sub-lane `map-client-sub1`): its code readings, formats
and layouts, as section 6 of E24's design notes. The conventions of
[`E24-design.md`](E24-design.md) hold (its addresses, the manager, each reading compared with
VCMI 1.7.5 and confirmed by captures); decisions live in the epic file
([`E24-map-client.md`](E24-map-client.md)), done tasks in full in
[`E24-log-m6.md`](E24-log-m6.md).

## 6.1 The creature dialog on the map (M6 T1b1, read 2026-12-04)

The map's creature dialog is `creature_dialog` 0x4C6C50 over its own constructor,
`creature_dialog_create` 0x5F3B50 (read whole at T1b1; the battle's is `stack_stats_dialog_create`
0x5F3360, E17 design §12.1). Both share the procedure 0x5F4850, the picture 0x5F5060, the lines'
builders 0x5F5340 to 0x5F62F0 and the OK 0x5F6870, so `h3_ui::stats` (T1a) draws both; the map's
differs as follows.

- **Its arguments:** army, slot, hero, town, x, y, the upgrade's creature (-1 none), dismiss,
  interactive (the modal one; not interactive clears the upgrade and the dismiss), the Angelic
  Alliance flag. The hero screen (`hero_screen_proc` 0x4DDA3F) passes its hero's army (+0x91) and
  slot, the hero, no town, **(119, 20)**, and the dismiss when the screen is not view-only and the
  army holds more than one stack (`army_stack_count` 0x44ACC0, 0x4DDA0E); a right click shows it
  held (`dialog_show_held`), a left click runs it (`creature_dialog_run` 0x5F47F0).
- **The frame:** `CrStkPU.pcx` (0, 0, 298 × 311) in the **viewing player's** colours
  (`viewing_player` 0x4CEA20, 0x5F3D04; the battle's: the controlling hero's owner's); the name
  (203) at (20, 21, 258 × 19): the creature record's **plural** (+0x18, 0x5F3D44) whatever the
  count (the battle's by the count; MCL-Q200); the picture (0x5F5060).
- **The numbers:** a copy of the creature's record goes through `hero_bonuses_to_stack` 0x4E6120
  when a hero is given (0x5F3E11); each line shows the record's own value and the copy's: attack
  (+0x54), defense (+0x58), shots (the copy's alone, a shooter's), damage (the copy's, with the
  hero), health (+0x4C), speed (+0x50). **No health left line** (the battle's 215/216).
- **`hero_bonuses_to_stack`** (read whole): attack and defense plus the hero's (+0x476, +0x477,
  each held to 0..99); +5 to both for a dragon (flag 0x80000000) when the hero wears the Vial of
  Dragon Blood (127) or a worn combination holding it; the specialty (the table 0x679C80, 40 bytes
  a hero type): type 7 a dragon's attack, defense and both damages plus its +8, +0xC, +0x10; types
  1 and 4 for the specialty's creature or its upgrade (+4; not 146; the elementals 112 to 115 have
  no upgrade in RoE): type 1 attack and defense each plus ceil(the creature's own × 0.05 × ⌊hero
  level ÷ (creature level + 1)⌋) (the division whole, `idiv` 0x4E62B4; the rest in double
  precision), then speed +1 unless the creature has flag
  0x40; type 4 the static +8, +0xC, +0x10 and speed +1 for hero type 155 only; then (flag 0x40
  clear) speed plus the Necklace of Swiftness (97, or a worn combination holding it) 1, the Ring of
  the Wayfarer (69) 1, the Cape of Velocity (99) 2, a specialty of type 5 2; health plus the Ring of
  Vitality (94, or a worn combination holding it) 1, the Ring of Life (95) 1, the Vial of Lifeblood
  (96) 2, and for a living creature (flag 0x10) with the Elixir of Life (131) a quarter of its own
  health (rounded toward 0).
- **Morale and luck:** `army_stack_morale` 0x44B100 (army, slot, hero, town, no special ground,
  the Alliance flag, no clamp) kept at +0x68, its picture `imrl42.def` (219) at (23, 189, 42 × 38),
  frame the value held to -3..3 plus 3; `army_stack_luck` 0x44B3C0 (army, slot, hero, town, no
  ground, clamped) at +0x7C, `ilck42.def` (220) at (77, 189); their right-button texts
  `stack_morale_description` 0x44B960 and `stack_luck_description` 0x44C1C0 with the creature, the
  value, the hero and the town, no enemy, no ground (E17 design §12.4).
- **The buttons:** the OK (interactive only); with an upgrade, `Box46x32.pcx` at (74, 236) and
  `iViewCr.def` (item 300 = 0x12C) at (75, 237, 46 × 32), disabled while any resource of
  `upgrade_cost` exceeds the current player's (E09 survey §8.3); with the dismiss,
  `creature_dialog_dismiss_button` 0x5F6D50: `Box46x32.pcx` at (19, 236) and `iViewCr2.def` (item
  0x7803) at (20, 237, 46 × 32). **Neither:** the creature's ability text (record +0x30's string,
  `smalfont.fnt`, colour 4) at (20, 232, 192 × 41). Last the status line (`VARBack.pcx`, 224) as the
  battle's.
- **The answers:** the procedure's dismiss asks "Are you sure you want to dismiss this army?"
  (GENRLTXT 13; E08 survey §3.4), its yes the result 0x7803, on which `creature_dialog` clears the
  slot (`army_clear_slot`); the upgrade (300) pays and writes the upgrade (E09 survey §8.3). The
  buttons are disabled for a current player not human at this computer (0x5F47F0).
- **Ours (T1b1 part one):** the facts from the engine (`HeroInfo::facts`, GAM-HER-004, -005); the
  dialog `h3_ui::stats::Form::Map`; the builder `h3_map_view::creature` (`of`, `open`, the Dismiss
  question); the hot seat's `facts` from `observe`.
- **Recorded (T1b1 part two; the runbook's "The creature dialog"):** eight recordings over the
  original's hero screen (`clients/map/creature/set.toml`), the host's pixels masked: a stack
  alone (the ability text), one of three (the Dismiss; a lone Beholder: the plural), the Dismiss's
  question (a yes/no box at (240, 204), 320 × 192), a right click's held dialog (neither button),
  the specialty's creature with the map's primary skills and five artifacts (attack 6(11), speed
  6(10), health 14(15)), a creature not the specialty's, and morale's and luck's descriptions held
  (style 4 at (176, 108), 448 × 384); each **exact** (0 pixels) against ours from the engine's
  facts (`h3-map-view creature`). Settled: the name the plural (MCL-Q200), the picture the battle's
  DEF, morale's and luck's frames the B DEFs' (values 0, +1, +2 seen). On the hero screen the slot
  is clicked twice (the first selects it); the status line keeps the hint of the item last
  hovered (the Dismiss's under its question). The creature steps from group 2's frame 0 as the
  loop runs (item 201: group +0x38, frame +0x34).
