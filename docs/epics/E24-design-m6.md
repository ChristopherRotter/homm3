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

## 6.2 The split dialog (M6 T1b2, read 2026-12-05)

`split_dialog` 0x449E90 (this the source army; the source slot, the target army and slot, the two
keep flags) over its constructor `split_dialog_create` 0x449790 (both read whole at T1b2), its
procedure 0x44A180 (vtable 0x63B8F8 +0x24) and the scroll bar's callback 0x4496C0. One dialog for
the hero screen (flags 0, 0), the exchange (1, 1) and the garrisons (E08 survey §3.3).

- **The window:** `dialog_construct` at **(177, 20)**, 298 × 337, flags 0x12 (a shadow), the
  place fixed by `split_dialog` (0x449ED5), not its caller. The dialog is kept at 0x693878 while it
  runs: +0x6C the total t, +0x70 the source's count, +0x74 the target's, +0x78 m₂, +0x79 m₁, +0x7C
  the creature, +0x60 the bar, +0x64 and +0x68 the two edits.
- **The items, in order** (0x449864 to 0x449D93): `GPuCrDiv.pcx` (id 0, at (0, 0), the dialog's
  size), in the **viewing player's** colours (0x449F53: the message 0x200/0xD to item 0); the
  title (1) "Split %s" (GENRLTXT 257) with the creature record's **plural** (+0x18) at (0, 20,
  298 × 30), `bigfont.fnt`, colour 7, centred (align 1); two frames by the creature's town
  (`creature_backgrounds` 0x68290C, the neutral first; id −1) at (20, 54) and (177, 54), 100 × 130:
  the four elementals 112 to 115 take the neutral one in a map of RoE (`map_kind`, the game's
  +0x1F698, 0, 0x44994E; the creature dialog's 0x5F5060 has no such test); the creature's DEF
  (record +0xC) twice, ids 2 and 3, on the frames' boxes, frame 0 of group 2, flags 0x12 (the
  creature drawer; the procedure has no idle tick: they stand); the two edits (`edit_create`
  0x5BA920), ids 4 (the source, +0x64) and 5 (the target, +0x68), at (20, 218) and (177, 218),
  101 × 37, room 10, `bigfont.fnt`, colour 4, align 5 (centred both ways), no picture, the border
  argument 4 with no inset (their text box the item's); the scroll bar (6, `scrollbar_create`) at
  (21, 194), 257 × 16, horizontal and not blue (`iGPCrDiv.def`, `slider.pcx`), 10 ticks at first,
  the callback 0x4496C0, no page, no keys; `StatBar.pcx` (7) at (8, 312), 282 × 17; the status
  text (8) on it, `smalfont.fnt`, colour 1, centred, empty; the OK (0x7802, `iOk6432.def`, frames
  0 and 1, Enter) at (20, 263), 64 × 32; the Cancel (0x7801, `iCancel.def`, Escape) at (214, 263),
  64 × 30.
- **The counts** (0x449EFA to 0x44A0C3): a the source's, b the target's (0 when empty), t = a + b;
  m₁ and m₂ as the survey (§3.3; the hero screen's both 0). The bar's ticks t + 1 − m₁ (0x200/0x32),
  its value b − m₂ (0x200/0x31); the **target's edit focused** (+0x68's vtable +0x38 with 1); the
  edits' texts the counts ("%d", 0x200/3: the edit's `set text` 0x5BB950 puts the caret at the
  text's end). Then the modal run; at OK (0x44A0E2) the target's count held to [m₂, t − m₁], the
  source's t less it, a 0 empties its slot, the target takes the source's creature; Cancel changes
  nothing.
- **The bar's callback** (0x4496C0): the target's count m₂ + the value, the source's t less it,
  both texts set again (the caret to each text's end), the dialog redrawn whole.
- **The procedure** (0x44A180, after `dialog_proc_base`): a mouse move (type 4) over another item
  than the window manager's last (+0x3C) sets the status text: over the OK "Split %s" again (GENRLTXT
  257, the plural), over the Cancel GENRLTXT 258, over anything else (the background included)
  nothing; only items 7 and 8 redrawn. The buttons' clicks (0x200/0xD, 0x7800 to 0x7802) end the
  run with their id. **An edit's message 0x200/0xC** (0x44A213): the edit's text read (0x200/7)
  and `atoi`'d, held to **[0, t]** (not m₁'s and m₂'s bounds), the other count t less it, the
  other edit's focus taken (+0x38 with 0), the bar's value set to the **target's count** (not less
  m₂: off by one in the exchange, where m₂ can be 1), both texts set again, all redrawn.
- **What sends 0x200/0xC:** `edit_key` 0x5BAC50 after **every key it takes** (the caret keys
  included, 0x5BB0BC), and the edit's press (0x5BB287: the focus given with `dialog_set_focus`
  0x5FF490 unless it has it). So each key re-sets both texts from the held counts: the caret is
  always back at the end (Home and Left show nothing), a typed digit appends ("0" and 7 make 7, a
  count past t becomes t), a letter is dropped by `atoi`, BackSpace on the last digit gives 0; a
  press on an edit focuses it and unfocuses the other. Escape and Enter are not the edits'
  (0x5BBA20): the Cancel's and the OK's.
- **The hero screen** (survey §3.1): a slot selected, then another slot that is empty or holds the
  same creature clicked with the split button (127) pressed or Shift held: `split_dialog` with this
  army twice, flags 0, 0.
- **Ours (T1b2):** `h3_ui::split` (the dialog's items, its bar on `h3_ui::scrollbar`, its edits on
  `h3_ui::edit` with `Edit::set_text`, its OK and Cancel on the message box's `Open`; the bounds
  m₁ and m₂ as `Split::keep`, the hero screen's 0 and 0, the meeting's for T4); the map's builder
  `h3_map_view::split` (the stack's creature and counts from the view, the frame's town by the
  rules; the OK's counts as the engine's command: none when unchanged, a `Move` when a side is
  left empty, else the `Split` of the target's count, since `ArmyCommand::Split` keeps a creature
  on each side); `h3-map-view split` draws it alone after inputs, or applies the OK's command and
  prints the army. *Not built:* the elementals' neutral frame in a RoE map (the view does not tell
  a map's kind).
- **Recorded (T1b2; the runbook's "The split dialog"):** fifteen recordings over the original's
  hero screen (`clients/map/split/set.toml`), each **exact** (0 pixels in the dialog's box, or the
  hero's army after the OK or the Cancel the same as ours after the engine's command): as it
  opens onto an empty slot and onto the same creature, the right arrow twice, a drag, typed digits
  (appended, held to t, a letter dropped, Home moving nothing), the source's edit focused by a
  press with BackSpace, the OK's and the Cancel's status texts, the OK as a `Split` and as a
  `Move` (the source emptied), Escape, 12 345 Peasants (the neutral frame, five digits) and Pixies
  (Conflux's frame). Settled: the place (177, 20), the creatures standing (group 2's frame 0 read
  at every capture), the caret always at the text's end.
