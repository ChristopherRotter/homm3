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
  count (the battle's by the count; so does play, MCL-Q200, §6.56); the picture (0x5F5060).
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

## 6.3 The army dialog (M6 T1c1, read 2026-12-05)

One dialog for a join's group with no room (`army_full_dialog` 0x5D11D0: a local army of seven
slots, the group as one stack in its first free slot), a reward's creatures with no room
(`army_dialog_with` 0x5D12B0 from `grant_rewards`, title flag 0) and an own mine's Leave Guards
(the same from `visit_mine` 0x4A3A00, flag 1, the mine record's army): `army_full_dialog_create`
0x5D0B40 over `garrison_dialog_create` 0x5CE830 (the map garrison's exchange is the other caller,
M6 T4), its vtable 0x643854, run modally with the arrow cursor (`mouse_set_cursor(0, 1)`). Read
whole at T1c1: the constructors, `garrison_dialog_hover` 0x5D05F0, `garrison_dialog_proc`
0x5D0910; the town manager's `town_garrison_hover` 0x5C7400 and `town_garrison_hover_other`
0x5C8080 again for their texts; `town_garrison_click` 0x5D4C10's select (mode 0).

- **The window:** `dialog_construct` at **(125, 102)**, 549 × 392, flags 0x12 (a shadow). The
  dialog keeps the hero (+0x60) and its flag +0x6C (1 for the army dialog, 0 for an exchange):
  the hover's texts by it. The two bars are the **town manager's** (+0x11C the upper, +0x120 the
  lower; its +0x38, the town, 0): the selection, the hover and the split mode are the town
  screen's fields (+0x124 to +0x138, +0x19C the click's mode, +0x1C4 the split mode, +0x144 the
  status text's buffer), all reset at the build (+0x12C, +0x134, +0x124 to 0; +0x130, +0x138,
  +0x128 to −2; +0x1C4 to 0).
- **The items, in order:** `garrison.pcx` (0x94, at (0, 0), the dialog's size) in the **viewing
  player's** colours (0x200/0xD with `viewing_player`); `crest58.def` 0x64 at (28, 126), 58 × 64;
  a picture 0x7C (no file) at (28, 222), 58 × 64, the lower bar's portrait; the upper slots
  `twcrport.def` 0x65 + i at (92 + 62 i, 126), 58 × 64, frame 0; their counts 0x6C + i at
  (92 + 62 i, 175), 58 × 20, `Verd10B.fnt`, colour 4, align 2, empty; their frames
  `twcrport.def` 0x73 + i, frame 1, on the slots; the lower slots 0x7E + i at (92 + 62 i, 222),
  counts 0x85 + i at (92 + 62 i, 271), frames 0x8C + i the same way; `TStatBar.pcx` 200 at (7,
  369), 535 × 19; the status text 201 at (0, 369), 549 × 19, `smalfont.fnt`, colour 4, centred,
  empty; Split 0x9A (`iDv6432.def`, frames 0 and 1, the hotkey scan code 0x20) at (88, 314),
  64 × 32, **disabled at the build** (0x200/5 with 0x1000); OK 0x7802 (`iOK6432.def`, frames 0
  and 1, closing, Enter) at (399, 314), 64 × 30. No upper portrait 0x7A and no portrait frames
  0x7B, 0x7D (the town screen's): the bars' code hides items that are not there.
- **The title** (`army_full_dialog_create`): a text 0xCB at (0, 20), the dialog's width × 30,
  `medfont.fnt`, colour 7, centred: GENRLTXT 710 ("Leave Guards") with the flag, else GENRLTXT 36
  with the creature of the **first** filled slot of the upper army, its singular for a count of 1
  (+0x14), else the plural (+0x18); an empty army gives the empty name.
- **The bars** (`garrison_interface_create`, design §7.7's functions): the upper at (153, 228)
  (the dialog's corner + (28, 126)), kind 0xA1 (the crest), its picture and owner the hero's
  owner (+0x22), no hero, the given army, first id 0x64; the lower at (153, 324), kind 0xA2, the
  hero's portrait (+0x34), its owner, the hero, its army (+0x91), first id 0x7C. Their drawing
  is §7.7's (`garrison_bar_draw` and the rest; M7's to build, `map-client-sub2`): the crest at
  the owner's frame, the portrait, each slot's picture (creature + 2) and count, the frames.
- **The hover** (`garrison_dialog_hover`, at every mouse move over another item or with other
  keys held than the last, and again after every click): the mode −2 first. An upper frame
  (0x73 + i) or a lower one (0x8C + i), the bar's army there: with a stack selected (+0x130 ≥ 0)
  of the current player's bar, `town_garrison_hover` (the target noted; its split argument the
  split mode or Shift or Ctrl held), else `town_garrison_hover_other`. The portrait 0x7C: the
  mode 4 (the hero screen), **no text written**: the buffer's last text shown again. Split: with
  nothing selected TCOMMAND 3 ("Split army"), else TCOMMAND 0 with the selected stack's plural.
  `0x7800` (the town screen's Exit; never this dialog's OK 0x7802): TCOMMAND 8. Anything else,
  **the OK included**: the text emptied. Then the text into 201, items 200 to 201 drawn, their
  rectangle (7, 369, 535, 19) shown.
- **The texts with nothing selected** (`town_garrison_hover_other`, the flag 1): a filled slot
  TCOMMAND 33 ("Select %s (discarded creatures)") above, 34 ("… (hero's army)") below, with the
  singular for a count of 1, else the plural; the mode 0 (select). An empty slot: TCOMMAND 11
  ("Empty"), the mode −2. (The flag 0, an exchange's: 12 above, 32 below.)
- **The texts with a stack selected** (`town_garrison_hover`, no town): the **last** stack is the
  lower bar's only one with the target in the other bar. The same slot: TCOMMAND 4 ("View %s",
  plural), mode 1. The same creature: split, TCOMMAND 0 (singular), mode 5; the last, TCOMMAND 1,
  mode −1; else TCOMMAND 2 ("Combine %s armies", singular), mode 2. An empty slot: split,
  TCOMMAND 3, mode 5; the last, TCOMMAND 5 ("Cannot move last army to garrison"), mode −1; else
  TCOMMAND 6 ("Move %s", plural), mode 3. Another creature (with split too): TCOMMAND 7
  ("Exchange %s with %s", the selected's plural then the target's), mode 3. Both bars are the
  hero's owner's, so the owner tests always pass here.
- **The procedure** (`garrison_dialog_proc`, after `dialog_proc_base`): a mouse move over another
  item or with other keys: the hover. A left click (0x200/0xC) on a slot's frame or the
  portrait: `town_garrison_click` in the hover's mode, then the hover again. Split's command
  (0x200/0xD on 0x9A): the split mode on, both bars drawn again with the selected stack's
  creature (§7.7: every empty slot's frame and every other slot of that creature's, the selected
  none). A right click (0x200/0xE) on a slot's frame with a stack: `creature_dialog` held at (119,
  20) (no Dismiss; T1c2); on the portrait: the click in the hover's mode.
- **Select** (`town_garrison_click` mode 0): the hovered bar and slot become the selected; both
  bars' selected places −2, the selected bar's its slot, both drawn again (§7.7: the selected
  place's frame); Split enabled (0x200/6 with 0x4008) for a stack of the current player's bar,
  else disabled (0x200/5). The modes 1 to 5 (view with Dismiss, merge, move or swap, the hero
  screen, split) are T1c2's.
- **Ours (T1c1):** `h3_map_view::army` (the map's crate: its bars are M7's `h3_map_view::garrison`,
  `map-client-sub2`'s, which T1c1 builds on): `layout` the items in the executable's order (the
  title last), the bars by `garrison::show`, their selection's frames by `garrison::frames` (added
  to sub2's module at T1c1: whoever came first); `Open` the town manager's logic for this dialog
  (the hover's texts and modes, the select, Split's mode; *provisional* here until M7 T2c shares
  it with the town screen); `of` from the engine's `Decision::ArmyDialog`
  (the group above by slot, the hero's army below, the hero's owner, its type's large portrait:
  a map's own portrait is MCL-Q61's, T3; the title by the decision's mine); the hit test the
  topmost item whose area holds the point, hidden or disabled ones too. The status line over the
  portrait and the OK as the original's (MCL-Q201; since T9 play's portrait has its own text, §6.57). `h3-map-view army` (the engine's `MoveHero`
  one tile onto the mine or the event, then the inputs). *Not built (T1c2):* the clicks' modes 1
  to 5, the right press's creature dialog, the OK's `Close`, the dialog in play.
- **The clicks (`town_garrison_click` 0x5D4C10 modes 1 to 5, read whole at T1c2; the dialog's
  flag 1):** mode 1 (view) needs a target (+0x134): `creature_dialog` with the target bar's army
  and slot, its hero (+0x74: none for the upper bar), **no town**, at **(119, 20)**, modal, the
  Dismiss when the view-only global (0x6AA9D8) is clear and the target is not the lower bar or
  the lower bar's army holds more than one stack (0x5D4CDD). Mode 2 (merge) needs a selected and
  a target: the target's count plus the selected's, the selected slot emptied (with different
  bars and another creature in the target slot it takes the first slot of the target's army
  holding the creature: unreachable, the hover sets 2 only for the same creature). Mode 3
  `army_swap_slots` 0x44AD60 (a move into an empty slot, else a swap). Mode 4 (flag 1)
  `hero_screen_show` of the target bar's hero, then `adventure_full_update`, the dialog drawn
  again whole and the screen shown. Mode 5: the split mode off, `split_dialog` (the selected
  army and slot, the target's, the flags 1 for a bar that is not the upper or has a town of a
  garrison: here the lower's 1, the upper's 0). Modes 2, 3 and 5 test `player_is_human_both`
  alone. **Every mode 1 to 5 ends alike** (0x5D4D80, 0x5D5016 to 0x5D5108): both bars' selected
  places −2, the split mode off, both bars drawn again, the target and the selected cleared,
  Split disabled (0x200/5 with 0x4008); then the procedure's hover again. Modes −1 and −2 do
  nothing (0x5D5112). The engine's commands do what the modes do: `Move` merges into the same
  creature, moves into an empty slot and swaps (ADV-ARM-001, -002), `Split`, `Dismiss`.
- **The right press (`garrison_dialog_proc` 0x5D0959, T1c2):** on an upper or lower frame it
  makes that slot the hovered one (+0x124, +0x128) and, with a stack there, holds its
  `creature_dialog` at (119, 20) (no town, no Dismiss, the right-click flag); on the portrait the
  click in the hover's mode, then the hover; elsewhere nothing.
- **`split_dialog`'s bounds (0x449F6A to 0x44A01D, T1c2):** m₁ 1 when the keep-source flag is set
  and the source's army holds one stack, or the keep-target flag is set and the target's army
  holds one (MCL-Q202); m₂ 1 when the keep-target flag is set and the target's army holds one.
- **A group's stack's creature dialog (T1c2):** `creature_dialog` with no hero and no town passes
  no Alliance flag (0x4C6E1D): the numbers the creature's own, morale `army_stack_morale` of the
  group with no hero (the engine's `base_morale` and `stack_morale`, GAM-HER-005), luck none.
- **Ours (T1c2):** `h3_map_view::army`'s clicks: a move's `Answer::Command` (the engine's `Move`),
  a window's `Answer::Open` (`Opening::Creature`, `Split`, `Hero`) laid out by the host
  (`army::child` with a `Kit`) and given back (`Open::give`), every input then the window's
  (`Child`); the click's end at the window's close or the host's `Open::refresh` with the
  engine's view (`army::again`). `h3_map_view::creature` takes a stack of the group
  (`Whose::Group`), `h3_map_view::split` two slots of either army with the flags (`Shared`).
  `h3-map-view army` plays each command in-process, its OK the decision's `Close`, its `step`
  walks the hero after it (off the mine and on again). **In play** (`crate::army_play`, the
  `MCL-STUB-7` notice lifted for it): the visit's question for the decision asks the host at its
  opening (`timeline::Question::window`: no box, its OK's answer asked at once, the map still
  until the answer), the window hosts the dialog over the map (`dialogs::host`) with its assets
  decoded first, each move the session's `manage` (the engine's view again after it), the OK
  then the notice's `Close`; the hero screen's notice for the portrait.
- **Recorded (T1c1; the runbook's "The army dialog"):** twenty-five recordings
  (`clients/map/army/set.toml`), each **exact** at the first round (0 pixels in the dialog's box):
  as it opens (Leave Guards with no guards; make room for six Unicorns, the title's plural; one
  Unicorn and twenty Dwarves, its singular), the hover's texts with nothing selected (an upper
  stack's plural and singular, a lower's, an empty slot, Split, the OK emptied, the portrait
  keeping the last, the background), a press's select (the frame, Split enabled, the hover again:
  View), with a stack selected (a move to each bar, an exchange in a bar and across, Split's text,
  the hero's last stack's two refusals and its move in its own bar), Split's click (the split
  mode's frames, its hover over an empty slot and over another creature) and Shift. Settled: the
  place (125, 102), the counts' and the status line's colour 4, an event's empty box before the
  dialog (closed by Enter), the pointer parked off the dialog emptying the status line.

## 6.4 The recruit dialog (M6 T2a, read 2026-12-05)

The hire dialog (`H3RecruitMgr`, vtable 0x640C70) for every source of the original's: a dwelling's
(`dwelling_offer_hire` 0x4ABA50), a Refugee Camp's (`visit_refugee_camp` 0x4A4600), a War
Machine Factory's (0x4AA622), a town's dwelling (`recruit_dialog_init_town` 0x551560, the town
screen's: M7) and its Portal of Summoning. Read whole at T2a: its run `recruit_dialog_show`
0x54FEA0 (the manager's vtable +0), its window `recruit_window_create` 0x54E850 and cards
`recruit_card_create` 0x54FB90, `recruit_dialog_select` 0x5503A0, the bar's callback
`recruit_bar_scrolled` 0x54E800, `recruit_dialog_proc` 0x550940 but for the purchase (Recruit,
30722: T2b). The manager's fields as E08's survey (§5.1): +0x4C read-only (an ally's), +0x50 the
creature selected, +0x54 its count's pointer, +0x58 the card selected, +0x5C the four types, +0x6C
their counts' pointers, +0x84 the gold cost, +0x88 and +0x8C the first other resource and its
cost (−1, 0 for none), +0xAC the most, +0xB0 and +0xB4 the totals, +0xB8 the amount. The window
keeps the Recruit button at +0x50, Max at +0x54, the bar at +0x58, the cards' creatures at +0x5C.

- **The window:** at **(143, 16)** whoever opens it (0x54FEFF), 485 × 395, flags 0x12 (a shadow),
  kept at 0x69D5E8 while it runs. Its items in order (0x54E958 to 0x54F844): `TPrcrt.pcx` (0) in
  the **viewing player's** colours (0x200/0xD to item 0); four H3DlgFrames in `game_palette16`
  +0x5A (**entry 31**; flags 0x400), the cost's box (551) at (64, 222) and the total's (552) at
  (322, 222), 99 × 76, the available's (553) at (172, 222) and the amount's (554) at (246, 222),
  67 × 42; the title (550) at (15, 20), 456 × 26, `bigfont.fnt`, colour 7, align 1; then
  `smalfont.fnt`, colour 1, align 5 (centred both ways): "Cost Per Troop" (500, GENRLTXT 347) at
  (66, 224), 95 × 17; the gold's `resource.def` frame 6 (504) at (74, 243) and the other
  resource's (508) at (122, 243), 32 × 32; their numbers (512, 516) at (66, 279) and (114, 279), 48 ×
  17; "Available" (520, GENRLTXT 466) at (173, 223), 65 × 21, and its count (521) at (174, 245), 63 ×
  17; "Recruit" (525, GENRLTXT 17) at (247, 223) and the amount's **edit** (526) at (248, 245), 63 ×
  17, colour 4, room 10, "0", not focused; the bar (559) at (176, 279), 135 × 16 (horizontal, not
  blue: `iGPCrDiv.def`, `slider.pcx`), 10 ticks at first, no page, no keys; "Total Cost" (527, 467)
  at (324, 224), its icons (528, 529) at (332, 243) and (380, 243), its numbers (530, 531) at (324,
  279) and (372, 279); `StatBar.pcx` (560) and the status text (561) at (8, 370), 468 × 18, colour
  1, align 1; `Box64x32.pcx` backs (66 × 34, id −1) under **Max** (532, `ircbtns.def`, hotkey M) at
  (134, 313), **Recruit** (30722, `iBY6432.def`, Enter) at (212, 313) and **Cancel** (30721,
  `iCN6432.def`, Escape) at (290, 313), each 64 × 32. With no other resource (the third argument
  −1, the opening's selection's) the gold's icon and numbers stand **24 to the right**
  (0x54E8A3), and the show hides the other resource's four items (0x200/6 with 6); with one, the
  icons' frames are the resource (0x55008A). Neither changes with the selection.
- **The cards** (0x54F999 on, `recruit_card_create`): by how many types are not −1, x 193; 133,
  253; 30, 193, 356; 28, 138, 248, 358, y 65: the creature's town frame (542 + i,
  `creature_backgrounds` 0x68290C; the elementals neutral in a map of RoE), 100 × 130; the
  creature's DEF (534 + i, frame 0 of group 2, the creature drawer); a frame (538 + i) one pixel
  out, 102 × 132, the item a press on the card takes. The selection paints every card's frame
  entry 31, the selected one's **entry 36** (`game_palette16` +0x64).
- **The show** (0x54FEA0): the amount and totals 0; the title and costs; `recruit_dialog_select`
  with its refresh for each card from the last to the first, so the first ends selected; the bar
  reset to most + 1 ticks; Recruit disabled; the default cursor; modal.
- **The selection** (0x5503A0): the title "%s %s" (0x660344) with "Recruit" and the creature's
  plural; the gold cost, the first other resource (0x550404: the lowest of the six with a cost);
  **the most** min(gold ÷ its cost, the other ÷ its cost, the count); the amount held to it;
  **Recruit** enabled for an amount above 0, **Max** and **the bar** for a most above 0, none of
  the three when read-only; with the refresh the bar reset to most + 1 ticks and set to the
  amount; the texts: Available the count less the amount, the amount (the edit's text, its caret
  to the end), the costs and the totals; the frames' colours. A war machine's count is first set
  to 1 less the machine held (E08's §14).
- **The inputs** (0x550940): **a card's left press** on another card selects it (the amount 0,
  the bar 0, Recruit disabled, the selection with its refresh); on the selected card, or **any
  card's right press**, the creature type's dialog (`creature_type_dialog_create` 0x5F4210 at
  (119, 32), modal or held: T2b). **The bar** (0x54E800): its value the amount, Recruit by it, the
  selection. **The edit** sends 0x200/0xC at its press and after each key it takes (as the split
  dialog's, §6.2): its text `atoi`'d, held to [0, most], the bar set to it, Recruit by it, the
  selection. **Max** (or M while the edit has no focus): the amount the most. **The status line**
  (type 4) over another item than the last: Max's, Recruit's or Cancel's hint (`Help.txt` 553 to
  555, `recruit_dialog_hints` 0x6A7558), else empty. **The tick:** each message first steps every
  card's creature (`dialog_creature_step` 0x4EB060, a war machine's 0x4EB250) once the frame
  deadline passed, the deadline the later of now and itself + 100 ms.
- **Recorded beside the reading:** the item that takes the mouse is the hover's (a **disabled
  Recruit shows no hint**); **a disabled bar is darkened** after its draw (the base's
  `dialog_item_darken` 0x5FE800, as E27 §42's load bar; the buttons draw their disabled frame
  alone); the edit has no focus at the opening (a digit typed then goes nowhere); the cards'
  creatures run their idle groups under the frozen clock's steps (read at each capture).
- **Ours (T2a):** `h3_ui::recruit` (common, additive: the window's items, the cards, the bar on
  `h3_ui::scrollbar`, the edit on `h3_ui::edit`, Max, Recruit and Cancel on the message box's
  `Open`, `message::outline_in` and `message::Open::key_on` added; `Open::show` a card's group and
  frame, its host's steps; `Answer::Recruit`, `Cancel` and `Creature` its host's); the map's
  builder `h3_map_view::recruit` (`of` the engine's `Hire` with any `HireSeen`: each creature's
  card by the battle's tables and the rules, its count and cost, the viewer's treasury, read-only
  for another player's source as the view tells its owner; `open`); `h3-map-view recruit`. The
  situations' `resources` choose the engine's difficulty whose human start they are
  (`creature::begin`), so the engine's treasury is the one the harness writes.
- **Recorded (T2a; the runbook's "The recruit dialog"):** eighteen recordings
  (`clients/map/recruit/set.toml`), each **exact** (0 pixels in the dialog's box) once ours took
  the hover's item and the darkened bar: as it opens on an Archers' Tower (one card) and a Golem
  Factory (four), a card selected and Max after it, Max then a card, Max by its button and by M,
  the bar's arrow and drag, typed digits (appended, held to the most, BackSpace, unfocused),
  the three hints, Angels (their gem beside the gold), and nothing in the treasury.
- **The purchase** (T2b, read 0x550AF2 to 0x550E1B; Recruit, 30722): with an amount of 0 and one
  creature (+0x60 −1) the dialog closes, nothing bought (0x550B04); **a war machine** (creature
  flag 0x40) first adds the amount to the hero's backpack count (`hero_backpack_count` 0x4D90C0
  with 1): above 64 GENRLTXT 327, nothing bought (MCL-Q203: the engine does not test it); then
  per unit `hero_give_artifact` 0x4E3070 with the machine's artifact (146 → 4, 147 → 6, 148 → 5);
  **another creature** `army_can_take` 0x44AC50 on the army (+0x98): none, a box of style 1 (an
  OK), nothing bought, the dialog as it was: GENRLTXT 18 when +0x9C is set (a town's dwelling,
  `recruit_dialog_init_town`), else GENRLTXT 426 printf'd with the creature's singular (record
  +0x14) for an amount of 1 and its plural (+0x18) else (a creature past 150: empty); room:
  `army_add_stack(army, type, amount, −1)`. Then the gold (+0x84 × amount, the current player's
  +0xB4) and the other resource (+0x8C × amount at +0x9C + 4 × +0x88) paid, the count lowered
  through its pointer (+0x54, i16), the amount 0, the bar at 0 (+0x58's vtable +0x38), Recruit
  disabled (by the amount); **one creature, or a town's dialog (+0x48 98, set by
  `recruit_dialog_init_town`; its +0x90 the dialog never reads), closes**; several stay open:
  `recruit_dialog_select` of the card selected with its refresh, `status_window_choose` 0x415DE0
  (1, 1, 1: the hero's army after), the window redrawn. Neither the treasury nor the count is
  tested again (the selection's most bounds the amount). Max (532) the most; Close (30721) closes.
- **A card's creature dialog** (`creature_type_dialog_create` 0x5F4210, read whole at T2b; the
  Altar's, the Skeleton Transformer's and one more caller's too): at (119, 32), 298 × 311, flags 0x12,
  the creature dialog's vtable and procedure; `CrStkPU.pcx` in the viewing player's colours; the
  plural at (20, 21); `creature_dialog_picture` with the town (the four elementals 112 to 115
  neutral in a map of RoE, game +0x1F698 0) and a count of 0 (none drawn); the attack, defense,
  shots, damage (no hero), health and speed lines, each the record's value twice; **no morale and
  luck**; its OK when modal; the ability text (record +0x1C) at (20, 232); the status bar at (7,
  285). A left press on the selected card runs it modally (`creature_dialog_run` 0x5F47F0), a
  right press holds it (`dialog_show_held` 0x530D30): the recruit dialog's procedure runs under
  neither, so its cards stand.
- **Recorded beside the reading (T2b):** Enter with no amount does nothing (`enter-none`: the
  disabled Recruit takes no key, so 0x550B04's close is reached by nothing); the no-room box's
  plural and singular as read.
- **Ours (T2b):** `h3_ui::recruit::Open::again` (the purchase's refresh), `h3_ui::stats::Form::Type`
  (the creature type's dialog); `h3_map_view::recruit::Open` runs the dialog with what shows over
  it (`Child`: the creature type's dialog modal or held, `creature::open_type` at
  `creature::TYPE_AT`; the no-room box, `no_room_box`), its answers the engine's
  (`Answer::Command`: Recruit `HireAnswer::Buy` of the card's creature and the amount, Cancel and
  Escape `Close`) and the view after them (`Open::after`: the engine's `HireReject::NoRoom` the
  box, another refusal shown as it is, the hire still open the counts and the treasury again, the
  hire closed closed: the engine closes a source of one creature after its purchase, as +0x60);
  `h3-map-view recruit` plays them in-process (`answer closed`, `army hero`, `treasury`).
- **In play** (`h3_map_client::recruit_play`, in place of the hire's notice, `MCL-STUB-7`
  narrowed): the hire questions asked (a dwelling's `Ask::Hire`, ADVEVENT 35; a dwelling of class
  20's ADVEVENT 36, a Refugee Camp's 112 and a War Machine Factory's 157, `asks::Recruit`; their
  OK the engine's accept), then the engine's `Decision::Hire` hosted over the map
  (`Question::window`), its answers the session's, the cards stepped by the host's clock
  (`h3_ui::stats::Steps`, 100 ms, none while a window shows over it); closed, the hero's army and
  the treasury's change the engine's after it (the purchases are no visit's events). The hire and
  the army are read from the engine's projection (`Session::decision`, `Session::army`: the fold
  of the seat's frames carries no hire, SRV-STUB-5, and places no creatures joined, SRV-STUB-9).
  The map under the dialog shows each purchase that leaves it open in its status window at once, its
  resource bar at the close (§6.57; T2b left both to the close).
- *The engine's other sources:* a War Machine Factory's three machines (their counts 1 while the
  hero lacks each, the engine's stock), a Refugee Camp's creature (the engine's draw at the map's
  start, written into the original's game by the harness: `camp = true`), an ally's dwelling
  read-only (the teams in the situation's map, `teams_in_map`).
- **Recorded (T2b; the runbook's "The recruit dialog"):** twenty-one recordings more, each exact
  (0 pixels in the dialog's boxes, or the hero's army and the treasury after a close): a source
  of one creature bought by Recruit and by Enter (closed), Enter with no amount (nothing), Cancel
  and Escape, a Golem Factory's purchase (open again, the card kept, its count, the treasury) and
  two purchases then Escape (two stacks joined, both paid), the no-room box by the plural, the
  singular and its OK, a card's creature dialog modal, its OK, held and released, an Angel's gem
  paid, the War Machine Factory (as it opens, the Ballista bought: open, its count 0; closed: the
  army unchanged, the gold paid), a Refugee Camp (the engine's creature written into the
  original's: open, bought), an ally's dwelling (read-only).

## 6.5 The hero's facts in the engine's view (M6 T3a, 2026-12-06)

What the hero screen (T3b) and the status window show of a hero and the view lacked (MCL-Q61,
Q65, Q66, answered (a) at T0; MCL-Q36's morale and luck with them), added to the engine's view in
one `cross-lane` pull request at **protocol v114** (game state hash v47, map import v33). One
derivation each, the engine's (`h3-heroes`, the global trap "Hero-level properties").

- **The looks** (GAM-HER-006; `h3_game::looks`): a hero's own name and portrait as the map gives
  them. The original loads SoD's disposed heroes (header list: type, portrait `0xFF` the type's,
  name empty the type's) onto the records by type, then each placed hero's or prisoner's body
  (AB and SoD: a name and a portrait, each behind its own flag) over its record; the client's map
  art read them so (design §5.29) and its recordings matched. The import fills
  `HeroDetailsSetup::look` (a body's; an empty name none) and `GameSetup::hero_looks` (the
  disposed heroes', by type); the build keeps `HeroLooks { types, heroes }` (the bodies' by hero
  id, the empty ones left out) in the progression beside the heroes' sexes; `HeroLooks::of` gives
  a hero's own over its type's, field by field. **Shape (the user's choice at T3a, over a field of
  `HeroInfo` with a fold's gap and over an index on the events):** a public table in every
  observation (`GameObservation::hero_looks`, shared, `Arc`), the same all game, which a fold
  keeps from its first: `GameEvent` and `AdventureEventKind` are `Copy`, so `HeroSighted` cannot
  bring a name. The table names a body's look by hero id, never by a drawn type (a random hero's
  look is its body's).
- **The totals** (GAM-HER-004 amended): `HeroFacts::primary` (`h3_heroes::primary_skills`: the
  base with the worn artifacts', between the ruleset's bounds, the original's +0x476 to +0x479),
  `morale` and `luck` (the hero's own, `hero_morale` 0x4E39B0 and `hero_luck` 0x4E36C0 without
  their clamp, as `hero_morale_and_luck` already summed them for the stacks; saturated to `i8`; the
  windows draw them held to -3..3) and `mana_max` (`h3_heroes::max_mana`, HER-MAN-001). Owner
  only, derived by `observe` and since E24 M8 T3c told to a session's viewer by `GameFacts` as
  they change (design-m8 §8.13). The Grail
  structures' +2 among them since E09 T83b (TWN-GRB-002), as the stacks'.
- **An offer's level** (HER-LVL-005): `h3_heroes::offered_level` (one above the known level, 1
  for a new skill, as `GainLevel` learns it); `LevelUpView::levels` and `LevelUpOpened`'s
  `levels`, computed when the level-up opens (the state hash leaves them out: the store's
  encoding holds the skills they follow from). `LevelGained` carries no level: the hero's
  details after it hold the skill's.
- **Play reads them** (the facts audit's rule, design §5.29; *provisional*, the agent's): the
  engine's tables (`h3_map_view::engine`) name a hero by `HeroLooks::of` (its id, `own_name`) and
  draw its portrait by it (the kingdom's list, the army dialog, a level-up's dialog); the names'
  text a by-type map of the view's looks (`engine::hero_names`: one hero of a type in a game),
  which play's painter takes in place of the map file's (`paint::Played::names`). The status
  window starts from `HeroFacts` (the totals, morale and luck held to -3..3; a hero without facts
  its base and 0); after each host reply (a walk, Space's visit, an answer, a
  level-up's answer, a battle's rest) the window reads the hero's facts through the host
  (`Session::facts`, `HotSeat::facts`) into the reply's gain (`finds::Gain::shown`,
  `reach::Hosted::shown`), which the timeline sets after its sums, or at the last level-up's
  close when level-ups follow. An offer's level is `LevelUpOpened`'s, a `LevelGained`'s skill's
  the folded details'. The tables' `artifact_skills` and `[map.level_up]`'s morale and luck stay
  for the test tooling alone (situations, `Ask::of`, recordings, records played without a host);
  `finds::max_mana` too (play never reaches it: a Magic Spring's facts are the record's).

## 6.6 The hero screen drawn as it opens (M6 T3b1, read 2026-12-06)

The hero screen (`hero_screen_show` 0x4E1800) as it opens from the hero list's portrait or an own
hero clicked on the map. Read whole at T3b1: its window `hero_screen_create` 0x4DE710 (11 KB; its
138 items tabled by one reader sub-agent), `hero_screen_refresh` 0x4E1A50 with its four helpers
(`hero_screen_list_slot` 0x4E1600, `hero_screen_army` 0x4D97F0, `hero_screen_worn` 0x4DAF90,
`hero_screen_backpack` 0x4DB1F0), `hero_screen_redraw_stats` 0x4E16D0, and the labels' path
(`dialog_static_texts_load` 0x5FF960 fills the table 0x68C710 from `jktext.txt`,
`dialog_static_texts_set` 0x5FFA30 gives kind 6's to items 103 to 111). The procedure's hover and
clicks (`hero_screen_proc` 0x4DD2D0) are T3b2's and T3c's.

- **The window** at **(64, 7)**, 672 × 586, flags 0x12 (a shadow), vtable 0x63EAE8, kept in
  0x698A78. Every place, size, font, colour, alignment and frame is a literal of the constructor;
  its one branch is the map's kind: before SoD `heroscr3.pcx` and no fifth misc position (items 20
  and 39), 136 items in place of 138. The items in order (`h3_map_view::hero::layout` builds them
  so): the background (0), the name (1, `bigfont`, colour 7, centred), "Level %d %s" (140,
  `medfont`), the portrait (45, 58 × 64), the labels 103 to 111 (the four primary skills' colour
  7 centred, the rest colour 1 left), the primary skills' numbers (46 to 49), the army's pictures
  (54 to 60, `twcrport.def`) and counts (61 to 67, `Verd10B.fnt`, right), the primary skills'
  pictures (50 to 53, `pskil42.def` frames 0, 1, 2, 5), the army's selection frames (68 to 74,
  frame 1), the secondary skills' pictures (79 to 86, `secskill.def`) with their lower lines (87
  to 94: rows 300, **347**, 395, 443) and upper lines (95 to 102), the layer under each worn
  position (21 to 39) then the positions themselves (2 to 20, `artifact.def`, the original's
  order: head (444, 22), shoulders (503, 234), neck (444, 72), right hand (318, 61), left hand
  (497, 176), torso (444, 123), right ring (366, 61), left ring (545, 176), feet (450, 287), misc
  1 to 4 (318, 135; 334, 185; 350, 236; 366, 287), the four machines (499, 22; 545, 22; 545, 68;
  545, 114), the book (545, 303), misc 5 (316, 287)), the backpack (40 to 44, x 338 + 46k, y
  357), morale (116, `imrlb.def`) and luck (117, `ilckb.def`), the specialty (118, `un44.def`),
  the experience's and spell points' pictures (119, 120: `pskil42.def` frames 4, 3), the crest
  (141, `crest58.def`), the kingdom's heroes (130 to 137, 48 × 32 at (611, 87 + 54k)) and their
  frame (138, `hpsyyy.pcx`), `HeroBar.pcx` (114) and the status line (115), the specialty's name
  (139), the experience (112) and the spell points (113), then the buttons: Split (127,
  `hsbtns9.def`), Quest Log (128, `hsbtns4.def`, Q), Dismiss (129, `hsbtns2.def`, D), Exit (30720,
  `hsbtns.def`, Enter and Esc), the backpack's arrows (77, 78: `hsbtns3.def`, `hsbtns5.def`), Loose
  (122, `hsbtns6.def`, L), Tight (124, `hsbtns7.def`, T), Tactics (126, `hsbtns8.def`, B).
- **The refresh** (0x4E1A50): the background in the viewing player's colours; the name; the
  level line by GENRLTXT 343 with the class's name (a Gem in campaign 15 "Sorceress", GENRLTXT 736:
  no campaigns here); the kingdom's list (hidden on the view-only screen); every army selection
  frame hidden; Dismiss (below); the large portrait; the stats' redraw; the specialty's frame (the
  hero type) and HeroSpec's short name; the experience by `%d`; Loose or Tight selected by bit 0 of
  +0x48; Tactics enabled when the hero knows Tactics, selected by bit 1; the spell points by
  `%d/%d` with the most Knowledge × 10 × (1 + Intelligence's factor) (the engine's
  `HeroFacts::mana_max`, HER-MAN-001); the crest the owner's colour; the army (a stack's frame its
  creature + 2 and its count, an empty slot's picture and count hidden); the secondary skills in
  the hero's order (frame 3 × the skill + the level + 2, the level's name above the skill's, the
  places past them hidden); each worn position (its artifact's frame; an empty one hidden unless a
  worn combination locks its slot: the slot's locks fill its highest-numbered empty positions,
  frame 145); the backpack's first five, both arrows enabled only past five; Split disabled.
  **The stats** (0x4E16D0): each primary skill shown 99 above 99, itself above 0, else 0 for
  Attack and Defense and 1 for Power and Knowledge; morale and luck frame 3 plus the hero's own
  held to −3..3 (the army's alignments do not count: `hero-extremes`' four towns and the undead
  show 0 in both games).
- **Dismiss** (0x4E1A56 to 0x4E1C2B): disabled for the scenario's lost hero
  (`hero_mission_critical`: `Conditions::loss`), a town's visitor shown on its entrance, the
  player's one hero with no town, the screen from the town or a tavern (`hero_screen_no_dismiss`)
  and the view-only screen. Ours takes the first three (the visitor the host's to tell); the last
  two are M7's and T3c's.
- **The kingdom's heroes** (0x4E1600): the player's heroes from the list's top (the window's
  +0x60, 0: at most eight heroes) in the hero list's order, each by its small portrait; the frame
  over the shown hero's row (moved by 0x200/0x35). Ours: the viewer's heroes on the map in the
  kingdom list's order (`engine::panels`': the view's `hero_list`, at a new game the types'
  order), so both games number a situation's heroes alike.
- **Ours** (*provisional*, the agent's): `h3_map_view::hero` (`of` from the engine's view: the
  details, facts, army, formation and tactics, the looks, the rules' classes and artifact slots,
  the catalogue's families `hero`, `hero-class`, `hero-specialty`, `secondary-skill`,
  `skill-level` and the new `hero-screen` over JKTEXT's records 1 to 9; `layout` the items with the
  refresh's states); the layout's `[hero]` names each of the 19 positions by the rules' slot and
  rank (the import's own order, `h3_map::import::codes::WORN`), which the rules turn into the
  engine's position (the engine numbers misc 5 before the machines and the book, ADR-0013 point
  1); an artifact's frame its handle (the packs list the artifacts in the original's order).
- **Recorded** (`h3map.py hero`, `clients/map/hero/set.toml`): the situations give each hero its
  experience (a new game draws it: Orrin's 46 against the engine's 66) and, until T3b3, **the
  Catapult at position 16 in the map** (MCL-Q204: the original gives every hero one, a map's
  artifacts or not: `hero_reset` 0x4D896D writes artifact 3 at +0x1AD, `load_hero_body` 0x502612
  into a map body's position 16; since T3b3 the engine's heroes wear it too, GAM-HER-001, and
  `worn = []` keeps the type's war machines off); a tight hero is tight in the original by the harness's
  write (`tight`: ADV-QUIRK-8, the original resets every placed hero to loose, fixed in every
  profile). The pointer parked off the screen leaves the status line empty in both.

## 6.7 The hero screen's status line (M6 T3b2a, read 2026-12-06)

The hover of the hero screen (§6.6's window): read whole at T3b2a, `hero_screen_hover` 0x4DB660
(0x728 bytes) and the top of `hero_screen_proc` 0x4DD2D0 that calls it, with the window's mouse
move as `dialog_item_message` 0x5FE4F0 names its item. The presses' boxes are T3b2b's, the
selection's and the moves' texts T3c's.

- **When** (0x4DD31C to 0x4DD344): a mouse move (type 4) whose item (the message's +8) is not the
  window manager's last (+0x3C): that one kept, then the hover. Shift's press or release (key
  0x2A or 0x36) and every 0x200 message set +0x3C to −1 (the next move hovers again; Shift
  changes no text). With an artifact held on the cursor (`held_artifact` 0x698A88 ≠ −1) the hover
  writes nothing (T3c's).
- **The item** is the one the items' own handlers name (`dialog_item_message` type 4,
  0x5FE6DA): the newest whose box holds the point and whose state has the flag 2 (every item's at
  its build, `dialog_item_init`: state 6). The refresh hides with the flag 4 (an empty worn
  position or backpack place, an army slot's frame and an empty slot's picture and count:
  0x200/6 with 4) and disables with 0x1000 (Dismiss, Tactics, Split, the arrows: state 8),
  neither of which the naming tests: **a hidden or disabled item takes the hover** (as the army
  dialog's, §6.3). Only the kingdom's rows past its heroes lose the flag 2
  (`hero_screen_list_slot`); the background under them says the same nothing. Off the window no
  item: nothing.
- **The texts** (`HeroScrn.txt`, `heroscrn_load` 0x5B97C0: its records 0 to 32 at 0x6A8014 +
  4 k), written into the status line 115 by 0x200/3, then items 114 and 115 drawn:
  - a worn position (2 to 20; the hero's +0x12D) or a backpack place (40 to 44; +0x1D4): none
    there 11 "Empty" (a position a combination locks holds none: "Empty"), the Spell Book 14
    "View Spells", else 15 "View %s Info" with the artifact's name;
  - the portrait 45: GENRLTXT 16 "%s the %s", the name and the class's name (a Gem in campaign
    15 GENRLTXT 736);
  - a primary skill's picture (50 to 53): 1 "View %s Info" with PRISKILL's name (0x6A5390);
  - an army slot's frame (68 to 74) with nothing selected (`hero_screen_selected_slot` −1): an
    empty slot 11, else 10 "Select %s" with the creature's **singular** name (+0x14) whatever
    its count. With a stack selected (T3c): the selected one itself 10 too; on the view-only
    screen 10 or 11; else an empty target 20 "Split %s" in the split mode, 12 "Move %s"
    otherwise, with the selected's plural (+0x18); the same creature 19 "Combine %s" (plural);
    another 13 "Exchange %s with %s", the selected's singular then the target's;
  - a secondary skill's picture, lower or upper line (79 to 102, place k = (id − 79) mod 8):
    below the hero's count (+0x101) 21 "View %s %s Info" with the level's name (SKILLLEV) and
    the skill's of the skill at place k + 1 (+0xE5); past it nothing;
  - the specialty's label 107, picture 118 and name 139: 27; the experience's label 108, number
    112 and picture 119: 9; the spell points' label 109, text 113 and picture 120: 22;
  - morale 116 and luck 117 by the sign of `hero_morale` and `hero_luck` with the same
    arguments as the stats' redraw (0, 0, the clamp): good 3 and 6, neutral 4 and 7, bad 5 and 8;
  - Loose 122: 23; Tight 124: 24; Tactics 126 by the flag (+0x48 bit 1) alone, the skill known
    or not (a new hero's flag is on in both games: Tactics disabled reads "Disable"): on 25
    "Disable", off 26 "Enable"; Split 127: 20 with GENRLTXT 44 ("creatures"); Quest Log 128: 0; Dismiss 129: 16
    "Dismiss %s the %s" (name, class); Exit 0x7800: 17;
  - any other item (the name, the level line, the labels 103 to 106, 110 and 111, the numbers,
    the army's pictures and counts, the layer under the positions, the arrows, the kingdom's
    list and its frame, the crest, the status line, the background) nothing.
- **Ours** (*provisional*, the agent's): `h3_map_view::hero::hint` (the text of an item of a
  `Screen`: its new `class`, `names` the stacks' singular names and `artifacts` the worn
  positions' artifacts, none at a lock) and `hero::Open` (`moved`: the item by `Dialog::item_at`,
  hidden and disabled ones too; a change writes the status line); the keys `map.hero.hint.*`
  over HEROSCRN (a new table: the client lane's pinned list in `h3-battle-client` names it,
  `cross-lane` with the user's consent) with contexts for morale, luck, the formation and Tactics;
  `h3-map-view hero --input hover:<x>,<y>`; the `Screen`'s Tactics split into `knows_tactics`
  (the button) and `tactics` (the flag). The selection's texts (12, 13, 19, 20 on a slot) wait for
  T3c's selection.
- **Recorded** (`h3map.py hero` with `inputs` and `pointer`, `clients/map/hero/set.toml`'s
  `hover-*`): every text above but the bad morale and luck (no situation's hero has them) and the
  selection's; a hidden item (an empty worn position, an empty backpack place, an empty slot's
  frame) and a disabled one (Dismiss, Tactics, Split) take the hover; the kingdom's portrait, a
  skill's place past the count and the pointer parked off the screen empty the line.

## 6.8 The hero screen's boxes of a press (M6 T3b2b1, read 2026-12-07)

The presses of the hero screen (§6.6's window) that show a box without changing the hero, the
hero's own items': read at T3b2b1, `hero_screen_proc` 0x4DD2D0's press branch (0x4DD3B4 to
0x4DD5E3, its jump table 0x4DE63C) and its cases for the portrait, the primary skills, the
specialty, the experience, the spell points, morale, luck and the secondary skills (0x4DD5EA to
0x4DD95D, 0x4DE4FC to 0x4DE5D8), `hero_primary_skill_box` 0x4D9990 (the meeting screen's copy),
`hero_morale_box` 0x4F32A0 and `hero_luck_box` 0x4F3540 whole, `message_box` 0x4F6570's
arguments and `message_box_layout` 0x4F5D80's place (0x4F6072 to 0x4F60B8). The other presses'
boxes (the portrait's biography, an artifact's description, the buttons' right-press texts, the
army's creature dialog, the kingdom list's hero popup) are T3b2b2's; the moves T3c's.

- **When**: a 0x200 message of subtype 12 (the left button pressed over an item) or 14 (the right
  button, with its flag 0x200 in the message's +0xC: E17 design §12.3), by the item that takes the
  press (the items asked newest first: `hero::Open::item_at`, as the hover's); with an artifact held
  (`held_artifact` 0x698A88) none of these boxes. The left button's box is an OK box (style 1),
  shown and run at the press; the right button's the same box without buttons (style 4) while the
  button is held. Every 0x200 message sets the window manager's +0x3C to −1 (§6.7): the next mouse
  move writes the status line again.
- **The boxes** (`message_box`'s x −1 centres across; its y −1 centres down, any other y is kept
  unless the box would reach the screen's last row):
  - a primary skill's picture (50 to 53): ARRAYTXT 2 to 5 (`primary_skill_descriptions`
    0x6A7540, by the skill) at **y 28**, one picture: type 31 + the skill (`pskill.def`), the
    subtype the value shown (the stats' bounds: 99 above 99, else itself above 0, else 0 for
    Attack and Defense and 1 for Power and Knowledge) | 0x10000, so its caption is
    `count_name_format` with the value and the skill's name (PRISKILL);
  - the specialty's label (107), picture (118) and name (139): HeroSpec's third column (the
    specialty record's +0x24, copied as it is), centred, no picture;
  - the experience's label (108), number (112) and picture (119): GENRLTXT 3 with the level, the
    experience the next level needs (`experience_by_level` 0x679C88 to level 12, past it the steps
    of × 1.2 truncated: HER-EXP-002) and the experience, centred, no picture;
  - the spell points' label (109), text (113) and picture (120): GENRLTXT 206 with the hero's
    name, its points and their most (Knowledge held to 1..99 × 10 × (1 + Intelligence's factor,
    a specialist's grown by 5 % a level): `HeroFacts::mana_max`), centred, no picture;
  - morale (116): `hero_morale_box`: ARRAYTXT 88 with 85, 86 or 87 by the sign of the hero's own
    morale (`hero_morale` with its clamp), then the hero's list (`hero_morale_description`
    0x4DC320) or, empty, line 108; at **y 28**, one picture: type 14, 15 or 16 by the sign
    (`imrl82.def` frames 4, 3, 2), no caption. Luck (117): `hero_luck_box`, the same with 62, 59
    to 61, `hero_luck_description` 0x4DCAC0, 77 and types 11 to 13 (`ilck82.def`);
  - a secondary skill's picture (79 to 86), lower line (87 to 94) or upper line (95 to 102) of
    place k below the hero's count (+0x101): the description at its level of the skill whose
    order (+0xE5) is k + 1 (the skill texts at 0x67DCF0, SSTRAITS' columns 1 to 3, copied as they
    are), centred, one picture: type 20 (`secsk82.def`), subtype 3 × the skill + the level + 2,
    captioned by the level's name and the skill's; a place past the count none.
- **Ours** (*provisional*, the agent's): `h3_map_view::hero::told` (the box of an item:
  `Told`'s text, picture by type and subtype for `finds::picture`, top) and `hero::Open::press`;
  `Screen` gained the level and the next level's experience (`h3_heroes::experience_for`, the
  rules' table: a new dependency of `h3-map-view`), morale's and luck's lists (the creature
  dialog's `hero_list` of `HeroFacts::morale_luck`) and each skill's number and level;
  `h3_ui::stats::describe::hero_morale` and `hero_luck` (the hero's own boxes over the battle's
  keys); the keys `map.hero.box.*` and the families `hero-specialty-text` and
  `secondary-skill-text` (raw); `h3-map-view hero --input click:<x>,<y>` and
  `rpress:<x>,<y>` (a press last, its box laid out over the screen and printed).

## 6.9 The hero screen's boxes of the things (M6 T3b2b2, read 2026-12-07)

The presses of the hero screen that show a box or a dialog over the other items: read at T3b2b2,
`hero_screen_proc` 0x4DD2D0's cases for the portrait (0x4DD660 to 0x4DD734), the worn positions
(0x4DDBCD to 0x4DDF4B), the backpack (0x4DE06B to 0x4DE15C), the army (0x4DD962 to 0x4DDA8C),
the kingdom list (0x4DE2E0 to 0x4DE353) and the buttons (0x4DE3D6 to 0x4DE4F7);
`artifact_box` 0x4D9A00, `artifact_description_text` 0x4DB3E0, `combination_assemble_prompt`
0x4D9CC0 and `hero_displayed_army` 0x52EAD0 whole; `def_button_message`'s right press
(0x45625F to 0x4562BC, 0x4567AD to 0x456830). The moves the left button makes (an artifact
picked up, a slot selected, another hero's screen, the answers' yes) are T3c's.

- **The press** (§6.8's 0x200 of subtype 12 or 14): the right button's flag (the message's +0xC
  bit 9) is kept in the procedure's argument (0x4DD31F) and picks the style (1, or 4 held) and the
  cases a single button takes. A DEF button (`def_button_message` 0x4567AD) turns a right press
  in its box into 0x200/14 when it is shown (bit 4), disabled or not: a disabled Split, Dismiss
  or Tactics shows its text. A kingdom list row past the kingdom's heroes lost the flag 2 (§6.7)
  and takes no press; the background under it shows nothing.
- **The portrait (45)**, both buttons, centred, no picture: a map's own biography (+0x3D9 set:
  the text at +0x3DE, empty when none); else, in a campaign other than 20, the hero type 156's
  campaign text (0x6A6948) for that type; else the hero type's HeroBios record (0x6A66D8) when the
  hero's name (+0x23) equals its type's (a byte compare), else **the hero's own name** (a renamed
  hero's box names it: the original's, kept in every profile, harmless).
- **A worn position (2 to 20)** with an artifact, none held. The left button: the Spell Book's
  (17) opens the book (T5), the Catapult's (16) GENRLTXT 313 in an OK box (x and y −1) with the
  Catapult's picture (type 8, subtype 3), any other picked up for a human current player (T3c).
  The right button: in SoD (game +0x1F698 ≥ 2) a combination (the setup's +0x14 ≠ −1) its
  description, `"\n\n"` (0x6603B0) and GENRLTXT 734 in a yes/no box (style 2) at y 28, no
  picture, its yes the disassembly (T3c); a part (+0x18 ≠ −1) whose combination has every part
  worn (the combination's 160 bits less each worn position's artifact, none left: 0x4E64C0)
  `combination_assemble_prompt`: the part's description, `"\n\n"` and GENRLTXT 733 with the
  combination's name, a yes/no box at y 28 with the combination's picture (type 8), its yes the
  assembly (T3c); else (and any artifact before SoD) `artifact_box` with the flag.
- **`artifact_box` 0x4D9A00** (named; the altar's, the meeting's and the market's too): the
  description in a box of style 1 or 4 at y 28, centred across; a Spell Scroll (1) with its
  spell's picture (type 9, subtype the scroll's spell), any other artifact none.
  **`artifact_description_text` 0x4DB3E0** (read whole): the setup's +0x10 (ARTRAITS' last
  column) as it is; a Spell Scroll's with its first `[...]` replaced by the spell's name (the
  spell table's +0x10), a `[` without its `]` dropping the rest.
- **A backpack place (40 to 44)** with an artifact, none held: the right button `artifact_box`'s
  box (inlined at 0x4DE0B2 and 0x4DE10B); the left picks it up (T3c).
- **An army slot (68 to 74)** with a stack, the right button: `creature_dialog` 0x4C6C50 of the
  hero's slot, no town, at (119, 20), its Dismiss offered for more than one stack on a screen not
  view-only, held (`dialog_show_held`); the selection kept, the screen refreshed after it. The
  left button selects (T3c).
- **The kingdom list (130 to 137)**, the right button: `hero_displayed_army` of the hero at the
  list's top plus the row (the player's heroes, +8) at level 2, moved to (420, 370) and held; the
  left button that hero's screen (T3c).
- **The buttons**, the right button alone, style 4, centred, no picture: Quest Log (128)
  Help.txt 295's second text (`adventure_hints` +0x24), Dismiss (129) HeroScrn 28, Loose (122)
  29, Tight (124) 30, Tactics (126) 31, Split (127) 32; Exit and the backpack's arrows none.
- **The hero quick view** (`hero_displayed_army` 0x52EAD0, read whole; the hero popup on the map,
  the town screen's heroes too): `dialog_base_create` 194 × 186 with the flags 0x12 (a shadow);
  `heroqvbk.pcx` (2000) in the hero's owner's colours (none: the viewing player's); the large
  portrait (2001) at (12, 13), 58 × 64; the name (2002) at (75, 13), 107 × 17, `smalfont.fnt`
  colour 4, left. From level 2: the four primary skills (2003 to 2006) at (74, 62), (101, 62),
  (129, 62) and (157, 62), 23 × 16, `smalfont.fnt` colour 4, centred, bounded as the hero
  screen's (99 above 99; 0 for Attack and Defense and 1 for Power and Knowledge at 0 and
  below); morale (2008, `imrl22.def`) at (14, 86) and luck (2009, `ilck22.def`) at (14, 103),
  22 × 12, the frame `hero_morale` or `hero_luck` held to −3..3 plus 3; the spell points (2010,
  "%d" of +0x18) at (154, 104), 27 × 13, `tiny.fnt` colour 4, centred. From level 1 with stacks:
  each stack at the next of seven places (0x682378: (45, 84), (81, 84), (117, 84), (27, 132),
  (63, 132), (99, 132), (135, 132); **packed**, an empty slot taking none), `cprsmall.def`
  32 × 32 at the creature + 2, its count below at (x, y + 34), 32 × 11, `tiny.fnt` colour 4,
  centred: at level 2 "%d", from 10 000 the thousands truncated with "k"; Disguise (+0x10E) as
  E12 read it (§2 of its survey), the owner seeing its own disguise.
- **Ours** (*provisional*, the agent's): `h3_map_view::hero::pressed` (a press's [`Pressed`]: a
  box `Told` of a style, the creature dialog of a slot, the quick view of a list row) over
  `hero::told` (both buttons' boxes) and `hero::Open::press` with the button; `Screen` gained the
  biography's source, each worn position's and backpack place's scroll spell, the combinations'
  questions, the buttons' texts and the listed heroes' quick views (`hero::Quick`: the status
  window's `HeroStatus` with its portrait, name, spell points and owner); the quick view drawn as
  the status window's hero (`status::hero_window`) with the army packed on the layout's
  `[hero_quick_view]`; the families `hero-biography` (HeroBios) and `artifact-text` (ARTRAITS'
  description, raw), the keys `map.hero.box.*` of the buttons, the Catapult and the
  combinations' questions. **Not built:** a map's own biography (the view lacks it,
  `MCL-STUB-102`), the campaign's, Disguise (the owner's own quick view shows the hero as it is; the
  engine casts it since E12 T28b) and the quick view's level 1 (another player's hero: the map's
  popup, later).

## 6.10 The hero screen's moves and buttons (M6 T3c1a, read 2026-12-08)

The left button's presses and the buttons' clicks of the hero screen (§6.6's window) but the
artifacts' (T3c2): read at T3c1a, `hero_screen_proc` 0x4DD2D0's click switch (0x4DD3E4 to
0x4DD5C4, its jump table 0x4DE5E0: 0x200/13 by the left button), its army case (0x4DD962 to
0x4DDBC8) and kingdom case (0x4DE358 to 0x4DE3D1) of the press switch, `hero_screen_hover`'s army
case (0x4DB775 to 0x4DB95B), `hero_screen_army` 0x4D97F0 whole and `hero_screen_show` 0x4E1800's
close (0x4E19AA to 0x4E1A4C). In play: T3c1b.

- **The army's press** (the left button; the selected slot `hero_screen_selected_slot`
  0x697738, the split mode `hero_screen_split_mode` 0x698A44, both cleared at the opening,
  0x4E183F): with nothing selected a stack is selected (its frame, Split enabled by 0x200/6 with
  0x4008), an empty slot nothing; the selected slot again: the split mode off, `creature_dialog`
  of the slot at (119, 20), modal, its Dismiss offered when the screen is not view-only and the
  army holds more than one stack, then nothing selected and the refresh; another slot, in the
  split mode or with Shift held (the message's +0xC & 3), empty or of the same creature:
  `split_dialog` of both slots with the flags 0 and 0, the split mode off; else the same creature
  merged into the target (its count added, the selected slot emptied) or `army_swap_slots` (a
  move into an empty slot, else a swap): **the split mode is not cleared there**, so a swap in the
  split mode leaves it on with nothing selected (the empty slots' frames shown). Each but the
  select ends with nothing selected, the army drawn again, Split disabled (0x200/5 with 0x4008),
  the screen drawn, and every one with the hover again (0x4DDA77: +0x3C −1, `hero_screen_hover`
  of the press's item). The engine's `Move` does the merge, the move and the swap (ADV-ARM-001,
  -002), its `Split` and `Dismiss` the rest (§6.2's split command).
- **The frames** (`hero_screen_army`): an empty slot's shown in the split mode alone (its picture
  and count hidden); a stack's shown when it is the selected one out of the split mode, or in it
  when it holds the selected creature and is not the selected one; else hidden.
- **The selection's texts** (`hero_screen_hover`, a stack selected, over another slot): an empty
  slot HEROSCRN 20 ("Split %s") in the split mode, else 12 ("Move %s"), the selected's plural; the
  same creature 19 ("Combine %s"), plural, the split mode or not; another 13 ("Exchange %s with
  %s"), the selected's singular then the target's; the selected slot itself 10, as with nothing
  selected. Shift changes no text.
- **The buttons' clicks** (0x200/13; a disabled button takes none): Loose clears +0x48 bit 0 and
  Tight sets it, Tactics toggles bit 1 (the engine's `Formation` and `Tactics`), then
  `hero_screen_refresh` (which keeps the selection's frames, `hero_screen_army`, and disables
  Split: a stack selected stays selected with Split disabled) and the screen drawn; Split the split
  mode on and the army drawn; the Quest Log `quest_log_open` 0x52E430 (unplaced: `MCL-STUB-103`);
  Dismiss GENRLTXT 23 in a yes/no box (style 2, centred) whose yes sets the window manager's
  +0x38 to 129 and closes the screen: `hero_screen_show` then calls `hero_leave_game` (the
  engine's `Dismiss`, GAM-MAN-003; disabled for the refusals' heroes, §6.6), from the adventure map
  `hero_loss_effect`, the minimap and the hero list drawn again; Exit (30720) closes it, which
  writes only the hero's day maximum (`hero_screen_day_maximum`). The hotkeys (§6.6): L, T, B, D,
  Q, Enter and Escape (Exit's).
- **The kingdom's press** (the left button, nothing selected, no artifact held): the list's place
  (its top + the row) shown: `hero_screen_list_place` and the screen's hero set, the refresh and
  the screen drawn (the split mode kept, no hover); the shown hero's row is the frame's item 138,
  which takes no press.
- **Observed** (the recording `tactics-off`): after a button's click by the mouse the status line
  holds the hover's text over the button with the new state (Tactics' "Enable" after the flag
  went off): the hover runs again after the click, though `hero_screen_proc` posts no move there
  (`input_post_mouse_move` only at Shift); *provisional*: the system's mouse move at the release
  of the button's capture.
- **Ours** (*provisional*, the agent's): `h3_map_view::hero::Open` moved to `hero/open.rs` with
  the buttons' input (`message::Open`), the selection and the split mode, the press's `Answer`
  (`Open(Opening)`: a box, the creature dialog modal or held, the split dialog, a quick view;
  `Command`, `Hero`, `Dismiss`, `Exit`) and what shows over it (`Child`, laid out by the host's
  `hero::child` with a `Kit`, given back by `Open::give`); `Open::refresh` after a command (the
  press's end, or the hover again after a button's click), `Open::show` for another hero;
  `hero::hint_selected`; the keys `map.hero.hint.move`, `.exchange`, `.combine` and
  `map.hero.box.dismiss`; `Screen::plurals` and `Screen::heroes`. `h3-map-view hero` plays the
  engine's commands in-process (`Move`, `Split`, a stack's `Dismiss`, `Formation`, `Tactics`, a
  hero's `Dismiss` at the close) and prints the hero's army and flags after.
- **Recorded:** twenty-one recordings (`clients/map/hero/set.toml`, `hero-army`): a stack's
  select and an empty slot's press, the selection's three texts, a move, a swap and a merge, the
  view's creature dialog with its Dismiss and its question, Split's mode, its text and its
  dialog, Shift's split dialog, a swap in the split mode (the mode kept), Tight's click with a
  stack selected (the frame kept, Split disabled), Tight's and Tactics' clicks, the hotkey T,
  Dismiss's question, the list's other hero; **each exact** (0 pixels inside every box), the
  original's army and flags after the inputs the engine's; `tactics-off` after the click's hover
  again (above).

## 6.11 The hero screen in play (M6 T3c1b, read 2026-12-08)

T3c1b (the user's cut of T3c1 mid-task) taken whole by the user at its start, over a cut of the
dismissal and the army dialog's portrait into a task of their own. No engine change.

- **Read** (`docs/exe/map.toml`): `hero_screen_show` 0x4E1800's close (0x4E1990 to 0x4E1A4C);
  its adventure map caller (`hero_move_loop`'s case 2, 0x408301 to 0x408406: `mouse_set_cursor(0,
  1)`, the ambient sounds, the screen with edx 0 and the stack arguments 0, 0, the ambient sounds
  again, `adventure_full_update(1, 0)`); the army dialog's mode 4 (`town_garrison_click`
  0x5D4EB7 to 0x5D4F06: the screen of the target bar's hero with edx 1, `hero_screen_no_dismiss`,
  then `adventure_full_update(0, 0)`, the dialog drawn again whole, `screen_show_rect` of the whole
  screen); `hero_leave_game` 0x4D9EC0's selection (0x4D9FC8 to 0x4DA191: with its first flag
  `mobilize_hero(0, 0, 1)` and `path_cancel` while the hero is still the selected one; out of its
  owner's list, the player's selected hero −1 when it was this one, the manager's +0x1EC and
  +0x20C 0 for the current player, `hero_list_update(0, 1, 1)`).
- **The dismissal** (the window manager's result 0x81, Dismiss's yes): the window destroyed, then
  `hero_leave_game(1, 0)` (off its tile, its slot out of the list drawn again at once, the
  selection −1), from the adventure map `hero_loss_effect` 0 (`killfade.82M`, the view drawn
  without it and dissolved), `minimap_redraw(1, 1, 0, 0, 0)`, `hero_list_update(-1, 1, 1)`; then
  the caller's `adventure_full_update(1, 0)`. No other hero is chosen: none selected after it (the
  status window the date's, Sleep and Cast drawn enabled as after any hero that left). The screen's
  other moves reach the map the same way: the whole update after the close.
- **Ours** (*provisional*, the agent's: read, not recorded):
  - **The timeline:** `Hosted::heroes` (play's host takes the hero screen): the selected hero's
    slot and the selected hero clicked on the map ask it (`Loop::hero_asked`, `HeroAsked`: the
    millisecond and the hero's place in the kingdom's list) where they showed its notice; the map
    runs the tick alone under it; `Loop::close_hero` as the town screen's close (into `Hosted`'s
    `closed` and `closes` for the headless loop), its `Closing::after` what the screen's moves
    changed (`engine::town_after` of the engine's views at the opening and the close: the rows and
    the status windows), with `TownAfter::dismissed` the hero the engine dismissed. A dismissal at
    the close: the lists as the engine's view has them after, drawn (`Loop::relist`), the hero off
    the map, the mouse-over and the selection (`Loop::leave`, shared with the town screen's moves),
    the dissolve (`Loop::lose`, `Then::Dismissed`); at its end the minimap, the lists and the
    close's whole update (`Loop::town_after`), the cursor shown, the actions given meanwhile.
  - **The client:** `crate::hero_play::HeroScreen` over T3c1a's `hero::Open` (the window's inputs,
    the windows over it by `hero::child`, each command the session's `manage` and the screen from
    the engine's view after it, a kingdom row `Open::show`, Exit, Dismiss's yes: the close, then the
    engine's `Dismiss`); `hero_play::Hosted` the `Dialog` over the map. The map's kind by the host's
    file's header (before SoD the other background; a session without a file SoD's); a town's
    visitor's Dismiss off (`town::played::visiting`: the viewer's heroes on a town's entrance at the
    opening, which the screen's moves cannot change); no fade (the army dialog's way). The keys L,
    T, B, D, Q, Enter, Escape and Backspace: `h3_sdl::Key::B` added (it was `Key::Other`; the client
    lane's inbox told; two of its `h3-client` test literals that named B as an unnamed key name G,
    `cross-lane` with the user's consent).
  - **The army dialog's portrait:** the lower bar's hero's screen over the army dialog without
    Dismiss, the inputs its own until it closes; then the click's end and the dialog drawn again
    from the engine's view (`army::again`, `army::Open::hero`).
- **Played** (`h3play.py run clients/map/games/hero-screen.window.txt` on `hero-army`'s map): the
  selected Knight's slot opens its screen, the kingdom's second row the Ranger's, its Pikemen moved
  onto the sixth slot, Tight (T) and Tactics (B) off; Enter closes; the Knight clicked on the map
  opens its screen again, Dismiss's yes dismisses it: off the map, the list and the minimap, the
  Ranger left unselected. Four commands, 57 of 57 frames read back exact, 61 of 61 changes the
  headless loop's.
- **Left:** the town screen's hero portraits (the visitor's, the garrison hero's: edx 1) keep the
  hero screen's notice: M7's, `QUEUE-ARCHIVE.md`'s inbox told (`hero_play::HeroScreen` with
  `no_dismiss`). The artifacts' moves: T3c2.

## 6.12 The hero screen's artifact held on the cursor (M6 T3c2a, read 2026-12-08)

T3c2 cut by the user at its start (2026-12-08) into T3c2a (the held artifact read, drawn and
recorded, the engine's moves played in `h3-map-view hero`) and T3c2b (the combinations' questions
and every artifact move in play); the stats while one is held **a read of the engine, no state**
(the user's choice over the engine's stats kept and over a held place in the hero model). Read:
`hero_screen_proc` 0x4DD2D0's worn case (0x4DDBCD to 0x4DE066) and backpack case (0x4DE06B to
0x4DE2DB), its press switch's tests of `held_artifact` 0x698A88 (0x4DD5EA to 0x4DE4FC), the arrows
(0x4DD46E, 0x4DD4E2), `hero_screen_worn` 0x4DAF90 whole, `hero_screen_worn_all` 0x4DB1D0,
`hero_give_backpack_artifact` 0x4E2F90 whole, `hero_screen_destroy` 0x4E1550's give-back.

- **Pick up** (the left button; a human current player): a worn artifact but the Spell Book's (17:
  the book, T5) and the Catapult's (16: GENRLTXT 313), or a backpack place's: `held_artifact` set,
  the artifact off the hero (`hero_remove_artifact`; a backpack's later ones move down, 0x4DE16F),
  `hero_screen_redraw_stats` (the primary skills, morale and luck: **not the spell points**, whose
  text only `hero_screen_refresh` draws), every worn position drawn again (and the backpack, for a
  backpack's), the cursor the artifact (`mouse_set_cursor(artifact, 4)`, drawn centred on the
  pointer).
- **Lit positions** (`hero_screen_worn`): a position that takes the held artifact
  (`hero_can_replace_artifact` 0x4E2840: its slot, the locks with the position's artifact gone)
  shows frame 144 at its item (2 + p), and what it showed (an artifact or a lock) moves to the layer
  under it (21 + p), hidden when empty.
- **With one held:** the hover writes nothing (0x4DB666); a worn left press drops it where it goes
  (else nothing, no box): equipped (`hero_equip_artifact`), the position's artifact held after it
  (a swap through the cursor) or the default cursor, in SoD `combination_prompt_after_equip`
  (T3c2b); a backpack left press inserts it at the place (`hero_give_backpack_artifact`: an entry
  past the last written as it is, **a gap** in the array, MCL-Q205) or shows `backpack_refusal_text`
  0x4E2ED0 in an OK box, centred (GENRLTXT 153 at 64, else 154 with its name: a war machine), the
  artifact still held. The army's presses, the kingdom's right press and the buttons' right
  presses and clicks work as before; every other press does nothing, the kingdom's left one too.
  Read again at every right press (M6 T6c2b, MCL-Q226: the user's hand test asked whether it
  aborts the move): it does not. `dialog_right_click` 0x5FF790 runs first (an item's hint
  alone); a press on no item does nothing (0x4DE4FC); a right release makes no item message
  (0x45007D); `held_artifact` is written only by the left presses, `hero_screen_show` and the
  close. Play keeps the original's (MCL-Q226 (a)); the test
  `with_an_artifact_held_the_other_presses_take_nothing` asserts the artifact still held.
- **Arrows** (77: the last first, 78: the first last): the array rotated up to its last filled
  entry (a held one is off it).
- **The close** (`hero_screen_destroy`): a held artifact given back (`hero_give_artifact`: the
  first position that takes it, else the backpack's first empty entry), the default cursor.
- **Observed:** after a drop the hover runs again over the item under the mouse (`held-swap-done`:
  the dropped position's text), as after a button's click (§6.10, *provisional*: the system's
  mouse move at the release); while a box shows over the screen the cursor is the default one
  (`held-full`), and after its OK the artifact again (`held-machine-refused-ok`).
- **Ours** (*provisional*, the agent's): the engine's moves stay whole (HER-ART-005), so the held
  artifact is the client's: `h3_map_view::hero::Held` (its number, its place in the engine, the
  worn position it is off) in `hero::Open` (`with_artifact_moves`; play's screen without them until
  T3c2b, `MCL-STUB-105`), `Answer::Refresh` for a pick-up or a put-back, each drop **one**
  `Manage::Artifact` from the held one's place (the position's artifact going back there, which
  the screen then holds: the original's swap), a backpack drop at the place or the end, the arrows
  one move each (in the backpack as shown: with one held off it, its index in the engine's moved
  along); the spell points' text kept across them until a refresh (the original's; drawn again in
  play: MCL-Q206 (b), §6.56); `Screen::positions`
  (each position's engine position), `carried`, `lit`, `refusal` (`Refusal::Full`, `Large`). The
  reads (`crate::held` in `h3-map-client`, each the engine's own derivation, in-process): the hero
  without the held artifact (**`GameState::artifact_off`**, h3-game, `cross-lane`: a copy with the
  hero model's removal, observed for the screen), the lit positions (`h3_heroes::check_move` of the
  drop, its own position too), the backpack's refusal (its most, then `check_move`), the give-back
  at the close (`h3_heroes::first_position` on the copy, else the backpack's end). `h3-map-view
  hero` prints the artifacts after the inputs (`artifacts`, `bag`) and the cursor; `h3map.py hero`
  compares them with the original's hero record and `mouse_set_cursor`'s type and frame, the held
  cursor's square centred on the pointer, a close (Exit's keys) by its after-state alone.

## 6.13 The hero screen's combinations' questions (M6 T3c2b1, read 2026-12-08)

T3c2b cut by the user at its start (2026-12-08) into T3c2b1 (the combinations' questions, in
`h3-map-view hero`) and T3c2b2 (the artifacts' moves in play); the original's once-per-player
memory of a combination's question **the client's, per session** (the user's choice over the
engine's player state and over a question at every completing drop). Read:
`combination_prompt_after_equip` 0x4DC100 whole, its callers in `hero_screen_proc` (0x4DDF92,
0x4DE010; the meeting's `swap_worn_click` 0x5AF88D, 0x5AF946 for T4), the worn right press's yes
paths (0x4DDC13 to 0x4DDE54), `hero_give_artifact` 0x4E3070 whole, `hero_screen_destroy` 0x4E1550's
give-back.

- **The memory** (the hero's owner's player record +0xE8, a bit per combination by its index,
  setup +0x14 or +0x18; kept in the save): set by `combination_prompt_after_equip` when the
  artifact equipped is a combination (its own bit, nothing asked) or when it asks, whatever the
  answer; by `hero_give_artifact` when the artifact given is a combination (worn or carried) and
  when an equipped part completes its combination (asked or not). The right press's questions
  neither read nor set it.
- **After a drop on a worn position** (SoD: game +0x1F698 ≥ 2; both the drop on an empty position
  and the swap, after `hero_equip_artifact` and **before** `hero_screen_redraw_stats`, the held
  artifact's change, `hero_screen_worn_all` and the cursor's): a combination sets its bit; a part
  (setup +0x18 = c) whose bit c is clear and whose combination has every part worn (its 160 bits
  less each of the 19 positions' artifacts, none left: `artifact_bits_any` 0x4E64C0; the swapped
  artifact is off the hero by then) sets bit c and asks GENRLTXT 733 with the combination's name
  (setup +0 of artifact c's record) in a yes/no box (`message_box` style 2), **centred** (x and y
  −1), with the combination's picture (type 8), **without the part's description** (the right
  press's `combination_assemble_prompt` puts it first, at y 28); its yes
  `hero_build_combination` 0x4DBF30 (c, the position). The screen under the box is drawn as
  before the drop (the positions lit, the dropped one as it showed). A drop back where the artifact
  was off asks too (the same path); a backpack's drop never asks.
- **The right press's yes** (§6.9's questions, a yes/no box modal by either button): a combination's
  (GENRLTXT 734) removes it (`hero_remove_artifact`) and equips each of its parts at the first
  position that takes it (0x4DDCDF: the hero screen's own copy of
  `hero_disassemble_combination`); a part's (`combination_assemble_prompt` 0x4D9CC0's 733)
  `hero_build_combination` (c, the part's position). Then `hero_screen_redraw_stats` (no spell
  points, MCL-Q206), every worn position drawn (`hero_screen_worn` 0 to 18) and the window drawn.
  Its no: nothing.
- **The close's give-back** (`hero_screen_destroy`: `hero_give_artifact` with the question's and
  the goal test's flags clear, 0x4E1590): no question and no build; a part that completes its
  combination on the body sets bit c, a combination given sets its own.
- **`hero_give_artifact`'s question** (its second argument set: the pickups, rewards, purchases;
  not the screen's), for an equipped part that completes its combination: the viewing player's
  hero with bit c clear the same centred box, its yes `hero_build_combination` (c, −1); with the
  bit set nothing; another player's hero built at once when that player's record +0xE2 is clear
  (a computer: every time, the bit not read), else nothing; then bit c set. The engine asks
  nothing there (`E08-rewards.md` §8.3): not the hero screen's.
- **Observed** (the recordings): the screen under the drop's question is the one before the drop
  (the dropped position lit and as it showed, `drop-assemble-ask`, `drop-swap-ask`), the
  original's hero wearing the artifact while it shows; after either answer and after a right
  press's yes the screen is drawn again with no hover of its own that differs (the park's move
  after the inputs writes the line).
- **Ours** (*provisional*, the agent's): the engine's moves stay whole, so the drop's move waits
  for the question's answer (`hero::Open::pending`: what the host would show of the original's
  hero meanwhile), then `Answer::Commands` (the move, then the assembly at the position at a
  yes; a drop back where the artifact was off the assembly alone or a lay-out again);
  `Screen::dropped` (`hero::dropped`, the host's with the held artifact: `Dropped::Whole` a
  combination, `Dropped::Completes` a part's with the position's artifact gone),
  `hero::assembly` (733 centred with the picture), the right press's yes the engine's `Assemble`
  or `Disassemble` at the position (the spell points' text kept, MCL-Q206). The memory is
  `hero::Open::combinations` (`with_combinations`, by the combination's number): the host keeps
  it per player (play's in T3c2b2, with the close's give-back setting it); `h3-map-view hero`
  begins each run with none, as a new game's player record. `h3-map-view hero --input
  rclick:<x>,<y>` and the harness's `rclick` (the right button pressed and released).
- **Recorded:** twelve recordings (`clients/map/hero/set.toml`, the situation
  `hero-carried-part` new), every one exact with the after-state: the drop's question over the
  screen (a necklace from the backpack, a swap, a part put back), its yes, its no, asked once
  (`drop-assemble-once`), the right press's yes and no of an assembly and a disassembly, and a
  combination's drop remembered (`combination-dropped-remembered`).

## 6.14 The hero screen's artifact moves in play (M6 T3c2b2, read 2026-12-08)

Taken whole by the user at its start (2026-12-08; offered: the reads and the moves in play
first, the cursor and the window's run after). Read: `mouse_set_cursor` 0x50CCA0's type 4
(`cursor_defs` 0x67FF38's fifth, `artifact.DEF`) and its hot spots (`cursor_hot_spots` 0x67FF50 +
(4 × 144 + frame) × 8), the pick-up's `mouse_set_cursor(artifact, 4)` (0x4DDF41) and
`hero_screen_destroy` 0x4E1550's give-back before `hero_screen_show`'s dismissal (§6.11, §6.13).

- **The cursor:** the held artifact's `artifact.DEF` frame (its number), every frame's hot spot
  (22, 22) (all 144 entries of type 4, read): the 44-pixel picture centred on the mouse, its x
  rounded down to even as every cursor's (0x50CE04, `Bugs::Original` only). The default cursor
  while a box shows over the screen (§6.12's observed), none under a held popup.
- **The memory** (§6.13): the drops' questions and a combination's drop set it (`hero::Open`'s,
  T3c2b1); the close's give-back sets a combination's own bit (given worn or carried) and a part's
  combination when the part completes it where it goes (`hero_give_artifact` with its question's
  flag clear: no question, no build).
- **The close:** Exit's (Enter, Escape), and Dismiss's yes before the dismissal: a held artifact
  given back to the first worn position that takes it, else the backpack's end (§6.12); in play it
  stays where it was picked up since T9 (§6.57).
- **Ours** (*provisional*, the agent's):
  - **The reads** through the `Host` seam (G, `MCL-STUB-106`: no query asks them over the wire):
    `Host::artifact_held` (`crate::held::Read`: the view as if the artifact were off the hero, the
    engine's worn positions that take it, the backpack's refusal, its place at the close; none for
    a hero not the player's own), `HotSeat::artifact_held`, `window::Session::artifact_held` and
    `artifact_moves` (play's session alone reads them: the screen elsewhere takes no artifact
    move). `crate::held` split into `read`, `takes` (the engine's positions), `lit` (the screen's
    order: its own position and each that takes it), `back` and `give_back` (the move, none where
    it already is); `h3-map-view hero` reads its own engine through the same functions.
  - **The memory** per player in the hot seat's seat (`hot_seat::Seat::combinations`,
    `HotSeat::remember`; `Session::combinations`, `remember`): a screen opens with it
    (`hero::Open::with_combinations`) and gives it back at its close (an error's close too), with
    the give-back's (`hero::given_back`, from the screen's `dropped` while it is held). Lost when a
    game is reloaded (T3c2b's choice).
  - **Play's screen** (`crate::hero_play`): made with the artifacts' moves when the session reads
    them; `Answer::Refresh` (a pick-up, a put-back) and every command's refresh lay the screen out
    from the session's read while one is held (the lit positions, the refusal, in SoD what a drop
    does); the close gives a held artifact back by the engine's move first (`MCL-STUB-105`
    lifted).
  - **The cursor:** `timeline::ARTIFACT_CURSOR` (4) and the layout's `[cursor]` `artifact_def`,
    `artifact_hot`; the painter draws it (and makes it the hardware cursor); `Dialog::artifact`
    (the hero screen's `Open::cursor`, the army dialog's hero screen's) chooses it over the arrow.
    Play takes `--drawn-cursor` as the window does (`h3play.py run --drawn-cursor`): the frames
    read back then hold the cursor.
  - **The recordings' cursor:** `h3-map-view hero --pointer <x>,<y>` draws a held artifact at
    the kept pointer; `h3map.py hero` passes it and compares the held cursor (masked since
    T3c2a).
- **Recorded:** the twelve recordings that end with an artifact held and the pointer kept,
  compared again with the cursor: **every one exact** (0 pixels, the after-state the original's);
  their digests recorded again, the other 134 drawn as kept.
- **Played:** `clients/map/games/hero-artifacts.window.txt` on `hero-carried-part`'s map: the
  Knight's necklace picked up, dropped on the neck (the Admiral's Hat's question), its No, picked
  up and put back (no question), picked up and Exit (given back where it was: no move); the screen
  again (no question: the session's memory); the Cleric's necklace onto the neck with no question
  (the same player and combination), the Necklace of Swiftness on the cursor, Exit (given back to
  the backpack, where the engine's swap left it: no move). Two commands; with `--drawn-cursor` 48
  of 48 frames read back exact, 48 of 48 changes the headless loop's; `hero-screen.window.txt`
  again 57 of 57 frames exact, 60 of 60 changes.

## 6.15 A map garrison's exchange (M6 T4a, read 2026-12-09)

T4 cut by the user at its start (2026-12-09): T4a the map garrison's exchange on T1c's army
dialog, T4b the meeting (its screen; cut again at its start). Read: `garrison_exchange_create`
0x5D0E00 whole, `garrison_exchange_dialog` 0x5D1130 again (E08 T108a1's reading), the upper bar of
`garrison_dialog_create` 0x5CE830 for its owner (0x5D0422 to 0x5D0446), `town_garrison_hover`
0x5C7400 and `town_garrison_hover_other` 0x5C8080 again for the owner tests and the flag's texts.

- **The dialog:** `garrison_dialog_create` with the hero, the owner (the record's colour +0x0, or
  −1 when its troops may not be taken out, +0x3C 0) and the record's army; the vtable 0x643890
  over the base's; its flag +0x6C 0 (the army dialog's 1). Then its own items after the base's:
  the title 0xCB at (0, 20), 549 × 30, **`bigfont.fnt`**, colour 7, centred: GENRLTXT 595
  ("Garrison"); a DEF picture 0xCA, **`AVCgar10.def` frame 0, at (190, 50), 128 × 64** (fixed:
  the anti-magic garrison's too, not observed). Run modally and destroyed; the moves change the
  record's army in place.
- **The upper bar** (kind 0xA1, the owner as its picture and its owner): the crest at the record's
  colour; for −1 no picture, the crest hidden (§7.7) and the bar no player's.
- **The texts** (the flag 0): the town's selects, TCOMMAND 12 above ("Select %s (in garrison)"),
  32 below ("Select %s (visiting)"); the rest the army dialog's (§6.3).
- **The owner tests:** `garrison_dialog_hover` runs `town_garrison_hover` only for a selected
  stack of a bar of the current player's, else `town_garrison_hover_other` (the select). Inside
  it the same slot views (before any owner test); a target of the same creature in a bar of the
  selected's owner merges (0x5C7532); every other target goes the empty slot's way (0x5C7609): an
  empty slot takes a move or a split (no owner test), a held one of another owner the select
  (0x5C7700, mode 0), of the same owner the exchange (TCOMMAND 7). The select enables Split for
  a stack of the current player's bar alone (§6.3). So at a garrison of no owner or an ally's the
  garrison's stacks are selectable (their frame shown, Split disabled) but never viewed by a left
  click (the hover over the selected stack is the select's again), taken, merged into or swapped
  with, and the hero's stacks (not its last) move or split into its empty slots; at an own
  removable one the army dialog's rules hold with the town's texts, a garrison's stack clicked
  again viewed with Dismiss (mode 1: the target not the lower bar). The engine's refusals
  (ADV-GAR-003: `NotOwn`, `OnlyEmpty`) are moves the dialog never offers.
- **Ours** (*provisional*, the agent's): `h3_map_view::army::Garrison` (the object index, the
  bar's owner) as `Army::garrison`; `of` from `Decision::Exchange` (the owner the view's
  garrison's, found by type and anchor, when `removable`, else none; none when the view does not
  show it); the layout's `[army]` `exchange_title_font` and `exchange_picture`; `Hints::town` for
  it; the owner tests in the hover and the select's Split (`Army::own`); the upper bar's stacks
  `creature::Whose::MapGarrison` (`ArmyRef::MapGarrison`, their creature dialog the group's: no
  hero, no town). A situation's garrison takes `removable` (the writer's flag; any other class
  refuses it). `h3-map-view army` and `h3map.py army` take the exchange (its vtable; a closed one
  compared by the situation's one garrison's army after). In play `crate::army_play` hosts it as
  the army dialog (`Notice::Garrison` asked as a window, `HostedWindow::Army`), each move the
  session's, its OK the decision's `Close`; `MCL-STUB-7` narrowed.
- **Recorded:** fifteen recordings (`clients/map/army/set.toml`, the situations `garrison-own`,
  `garrison-fixed` with its flag clear, `garrison-ally` Blue's with Blue Red's ally), **every one
  exact at the first round** (0 pixels; the closed ones' armies the original's): each as it opens
  (the big title and the picture, Red's crest, none, Blue's), the two selects' texts, an own
  garrison's exchange across the bars, the owner tests (a held slot only selected, an empty one
  moved into, a selected garrison's stack: Split disabled, the hero's only selected, clicked again
  only selected), an own garrison's stack viewed with Dismiss, a right press held, a take closed
  and a gift into an empty slot closed.
- **Played:** `clients/map/games/garrison-exchange.window.txt` on `garrison-own`'s map: the walk
  onto the entrance, the exchange hosted over the map, the Unicorns taken into the hero's fourth
  slot, the Archers swapped with the Dwarf, the OK; two commands, 48 of 48 frames read back exact
  (before and after merging `master` at E24 M8 T3c), every change the headless loop's (49 or 50,
  run to run), the status window's army after the close the exchange's.

## 6.16 The meeting's exchange screen as it opens, and its status line (M6 T4b1, read 2026-12-09)

T4b cut by the user at its start (2026-12-09) in four: T4b1 the screen as it opens with its status
line, T4b2 its boxes and every move, T4b3 an ally's hero's facts in the engine's view (the user's
`cross-lane` consent given at the cut), T4b4 the meeting in play. Read whole at T4b1: the window
`swap_screen_create` 0x5AAA80 (14.5 KB, 178 unrolled constructor calls; its items tabled by one
reader sub-agent), the manager's open `swap_manager_open` 0x5AE750, `swap_selection_reset`
0x5AE5B0, `swap_screen_refresh` 0x5B0EF0 with `swap_worn_refresh` 0x5AEF00,
`swap_backpack_refresh` 0x5AF150, `hero_skill_at` 0x4E23A0, the top of `swap_manager_proc`
0x5AFDF0 (its mouse move) and `swap_screen_hover` 0x5B08B0 with `artifact_hint_text` 0x4DB350
(`docs/exe/map.toml`). The presses' boxes and the moves (`swap_army_click`, `swap_worn_click`,
`swap_backpack_click`, the procedure's buttons `sub_5B10D0`) are T4b2's.

- **The window** at (0, 0), **800 × 600, no shadow** (flags 1), vtable 0x642428, the manager's
  +0x38; its items vector reserved to 125, every item added at the end in the vector's order (the
  draw order). The background `trade2.pcx` (map kind 2) or `trade.pcx`, in the viewing player's
  colours (0x200/0xD to the items of id 0). The chat's text 301 (325, 250, 148 × 306) and edit 300
  (over the status line, `TStatBar.pcx`, added after OK) are built in every game: empty, the edit
  draws what the line's picture draws (not built: the original's network play's). A network
  trade (the manager's +0x5C) adds two arrows and the button 302 `trrecb.def` (not built);
  otherwise `trarrowr.pcx` at (366, 250), 67 × 271, id 0, **where the visited hero's owner is not
  the viewing player** (an ally's: T4b3's to record).
- **The items** (each side the visitor's left, the visited's right; places the executable's
  literals): the primary skills' pictures 115 to 118 (`pskil32.def` frames 0 to 3 at (384, 17 +
  36 k)) shared in the middle; per side the specialty 105 (`un32.def`, (67, 45)), the
  experience's and the spell points' pictures 111 and 113 (`pskil32.def` frames 4 and 5, (103,
  45), (139, 45)), morale 107 (`imrl30.def`, (176, 45), 30 × 20) and luck 109 (`ilck30.def`,
  (212, 45)), the primary skills' numbers 3 to 6 (330, 27 + 36 k), 46 × 20), the name line 87
  ((44, 17), 200 × 20, right-aligned; the visited's left-aligned), the experience 81 and the spell
  points 83 ((103, 63), (139, 63), 32 × 20), Quest Log 85 (`hsbtns4.def`, (10, 44)), Split 103
  (`tsbtns.def`, (10, 132)), the backpack's arrows 99 and 101 (`hsbtns3.def`, `hsbtns5.def`,
  (46, 515), (299, 515)); the visited's ids one or five further (8 to 11 for the numbers) and
  its places 490 right (the specialty 491, the numbers 94 right and 1 up, the name 511, the
  buttons 730, the arrows 431); the portraits 1 and 2 ((257, 13), (485, 13), 58 × 64); the armies
  13 to 19 and 20 to 26 (`cprsmall.def`, (69 + 36 s, 131), 32 × 32) with their counts 65 to 78
  ((70 + 36 s, 153), 29 × 20, `tiny.fnt` right), the visited's 418 right; the layers 150 to 187
  and the worn positions 27 to 64 at the hero screen's places (§6.6) moved by (−270, 158), the
  visited's 432 right (the fifth misc position, ids 45, 64, 168, 187, only in SoD); the
  backpacks 89 to 98 ((68 + 46 k, 515), the visited's 432 right); the secondary skills 200 to 215
  (`secsk32.def`, (30 + 36 k, 87), the visited's 454 right); the status line 122
  (`TStatBar.pcx`) and 123 at (4, 578), 724 × 18; OK 30720 (`iOkay.def`, (732, 567), Enter).
  Texts in `smalfont.fnt` colour 1, centred but the names.
- **The open** (0x5AE750, `swap_selection_reset`, the refreshes): Split disabled; each side's
  portrait (the hero table's large one), "%s, Level %d %s" (GENRLTXT 139: name, level, class),
  the experience by `%d`, **from 10 000 on "%dk"** (thousands, truncated; no situation reaches it:
  a level drawn at the start, TRAPS), the spell points by `%d` (the points alone), the specialty's
  frame, the secondary skills in the hero's order (`hero_skill_at`; frame 3 × the skill + the
  level + 2; the places past them hidden), morale and luck frame 3 plus `hero_morale` and
  `hero_luck` (0, 0, 1) held to −3..3, the primary skills' totals shown as the hero screen's
  (§6.6), each army slot's picture (the creature + 2) and count, an empty slot's both hidden,
  each worn position as `hero_screen_worn` (a slot's locks in its highest-numbered empty
  positions, frame 145; the layers hidden), the backpack's first five, both arrows enabled only
  past five (else disabled and without the flag 2).
- **The status line** (`swap_manager_proc` 0x5B068B: a mouse move whose item is not the window
  manager's +0x3C, the hero screen's rule, §6.7; a hidden or disabled item takes it): the text
  formatted into the executable's `message_buffer` by the item, then the buffer into item 123,
  items 122 and 123 drawn. A portrait GENRLTXT 16; a primary skill's number or picture HEROSCRN 1
  with its name; an army slot HEROSCRN 1 with the creature's **plural** (+0x18; the hero screen's
  10 "Select" with the singular), an empty one the empty text; a worn position or backpack place
  `artifact_hint_text` (11 "Empty" also at a lock, 14 the Spell Book, 15 with the name); Quest
  Log 0; Split 20 with "creatures"; the specialty 27; the experience's and the spell points'
  **pictures** 9 and 22 (their numbers, the names and the counts nothing); morale 3 to 5 and luck
  6 to 8 by the sign; a secondary skill 21 with its level and name; **a skill place past the
  hero's skills formats nothing**: the line takes the buffer as the last formatter left it,
  the last hover's text, or at the opening `swap_screen_refresh`'s last `%d` (the visited hero's
  last stack's count; the open sends no hover, the pointer's first move does); any other item the
  empty text. While the chat's edit is active the hover writes nothing (no chat here).
- **Ours** (*provisional*, the agent's): `h3_map_view::meeting` (`Meeting`: the two heroes as
  their hero screens show them, `hero::of`, and the ally flag; `of` from `Decision::Meeting`;
  `layout` with the layout's `[meeting]`; `hint`; `Open` with the buffer, `moved`); the keys
  `map.meeting.title` (GENRLTXT 139) and `map.meeting.hint.army` (HEROSCRN 1), the rest the hero
  screen's and `map.status.thousands`; `h3-map-view meeting` (a situation's visitor stepped by the
  engine, `--input hover:<x>,<y>`) and `h3map.py meeting` (`clients/map/meeting/`). The chat, the
  network trade and an ally's hero (T4b3b) not built; since T4b3a the engine's view and the wire
  give the visitor's owner the ally's hero's facts as its owner has them while the meeting is open
  (`h3_game::hero_facts_of`, protocol v133; the log's "M6 T4b3a").

## 6.17 The meeting's boxes and its portraits' hero screens (M6 T4b2a, read 2026-12-09)

T4b2 cut by the user at its start (2026-12-09) in two: T4b2a the presses that change nothing (the
boxes, the creature dialog held, the portraits' hero screens), T4b2b every move and OK's close.
Read at T4b2a: `swap_manager_proc` 0x5AFDF0's presses whole (0x5AFF36 to 0x5B0645, its switch
0x5AFFE7 with the index table 0x5B07D4), the right branches of `swap_army_click` 0x5AF2B0,
`swap_worn_click` 0x5AF590 and `swap_backpack_click` 0x5AF990, `swap_manager_create` 0x5AE500
(+0x5C, +0x5D), `experience_for_level` 0x4DA3A0 and `swap_network_sync` 0x5AFBF0 whole, the start
of `swap_army_frames` 0x5AEDC0, and which box functions write the executable's message buffer
(`scripts/exe.py refs 0x6973D8 --group`). The moves (the left presses on the armies, the
artifacts and the buttons, `sub_5B10D0`) are T4b2b's.

- **The press** (0x200 of subtype 12, the left button, or 14, the right: the flag +0xC bit 9; Shift
  +0xC bits 0 and 1 for the army's): one switch over the item for both buttons. With an artifact
  held every case but the worn positions', the backpack's and Split's shows nothing (T4b2b). The
  procedure does not reset the window manager's last item at a press (the hero screen's does,
  0x4DD3BC): a move over the same item after a box writes nothing.
- **The boxes** (the hero screen's, §6.8 and §6.9, of the side's hero; style 1 for the left
  button, 4 held for the right, centred across):
  - a primary skill's number (3 to 6, 8 to 11): its side's `hero_primary_skill_box` (ARRAYTXT 2 to
    5 at y 28 with `pskill.def`'s picture captioned by the value shown and the name); **the shared
    pictures (115 to 118) the visited hero's** (0x5B05BC);
  - the specialty (105, 106) HeroSpec's text; the experience's picture (111, 112) GENRLTXT 3 with
    the level, `experience_for_level`(level + 1) and the experience; the spell points' picture
    (113, 114) GENRLTXT 206 with the name, the points and Knowledge (1 to 99) × 10 ×
    `hero_intelligence`; a secondary skill's place below the hero's count (200 to 215) its
    description with `secsk82.def`'s picture, captioned: each centred down; their numbers, the
    names and the counts none;
  - morale (107, 108) `hero_morale_box`, luck (109, 110) `hero_luck_box` (y 28, the sign's
    picture);
  - the right button alone: Split (103, 104) HEROSCRN 32, enabled or not (`def_button_message`
    turns the press into 14); a stack (13 to 26, its count 65 to 78) its creature dialog at (119,
    20), no Dismiss, held (`swap_army_click`, no owner test); a worn artifact its box (in SoD a
    combination's or a complete part's question, yes/no at y 28, modal: its yes T4b2b's), **the
    Spell Book's "This item can't be traded." (GENRLTXT 22) at y 28** in place of its description;
    a carried artifact its box when the hero passes `swap_backpack_click`'s owner test (in a hot
    seat the hero's owner on the viewer's team, else the viewer: an ally's computer hero's none);
    the Quest Log (85, 86), the arrows (99 to 102), OK and the rest none.
- **A portrait** (1, 2) by **either button**, nothing held, its hero the viewer's (and +0x5D set,
  outside a network trade always): `hero_screen_show`(hero, 1) at 0x5B00DB, its Dismiss disabled
  (`hero_screen_no_dismiss`), modal over the meeting; at its close the meeting redrawn whole and
  shown, `swap_selection_reset` (morale, luck, Split), `swap_network_sync` (a network trade's
  alone), then for the left button the refresh below. **Then the meeting takes a mouse move at
  the pointer's place** (observed, `portrait-exit`: closed by Exit's click over the visited
  hero's fifth backpack place, the line and the buffer "Empty" after it; the source not read, as
  the hero screen's hover again after a click, §6.10): the hero screen's presses left the window
  manager's last item −1, so that move writes the line. **Nothing draws the backpacks again**
  (`swap_backpack_refresh` is not called, T4b2a's follow-up): an artifact put into or taken out
  of the backpack in the hero screen leaves the meeting's backpack and its arrows as they were
  drawn (recorded: `portrait-stale`, the ring gone from the hand and absent from the backpack;
  the original's alone since MCL-Q207 (b), §6.56); after the right button's press the primary skills, the armies and the worn
  positions stay as they were too (`portrait-stale-right`, the ring still shown worn).
- **After every press but the right button's** (and the chat's edit 300): `swap_screen_refresh`,
  the window redrawn and shown, `swap_army_frames` (0x5B060C). A DEF button's left press never
  reaches the case (its click comes at the release: T4b2b).
- **The message buffer** (T4b1's status line keeps it over a skill place past the hero's count):
  the refresh after a left press leaves its last `%d` there (the visited hero's last stack's
  count, T4b1's opening value); a right press's box formatted in it (the specialty's, the
  experience's, the spell points', a skill's, luck's: `hero_luck_box` builds its text there,
  0x4F357F) leaves that text; the other boxes take theirs elsewhere (`hero_morale_box` a string
  of its own; the primary skills', Split's and the artifacts' boxes their tables'). The held
  creature dialog's lines (`creature_dialog_attack_line` 0x5F5340 to `creature_dialog_speed_line`
  0x5F62F0) and the hero screen's hover and refresh write it too: not followed.
- **Ours** (*provisional*, the agent's): `h3_map_view::meeting::pressed` (a press's `Pressed`: a
  box, a stack's creature dialog, a side's hero screen) over `hero::told` and `hero::pressed`;
  `meeting::Open::press`, `release`, `right_release`, `key`, `key_up`, `give` and `refresh`
  (the host's after the hero screen, then its move at the pointer's last place), its child drawn and boxed by `hero::Child::draws` and
  `boxes` (moved from `hero::Open`); `meeting::child` (a box, the creature dialog held at
  `creature::HERO_SCREEN`); the key `map.meeting.box.untraded`; `h3-map-view meeting` with the
  hero screen's inputs, hosting a portrait's hero screen with `crate::hero::Run` (`show`, `step`;
  `parts` and `load` shared); `h3map.py meeting` with the hero harness's verbs and the boxes as
  a stack; since the follow-up `refresh` keeps the items the original does not draw again
  (`meeting::kept`: the backpacks always, after a right press the primary skills, armies and worn
  positions too). *Not built:* the buffer after the held creature dialog and after the hero
  screen.

## 6.18 The meeting's moves and OK's close (M6 T4b2b, read 2026-12-09)

Taken whole by the user at its start (2026-12-09: the hero screen's parts reused, not duplicated).
Read whole: `swap_army_click` 0x5AF2B0, `swap_army_move` 0x5B0DA0, `swap_worn_click` 0x5AF590,
`swap_backpack_click` 0x5AF990, `swap_army_frames` 0x5AEDC0, the buttons' clicks `sub_5B10D0`
(named `swap_button_click`, *provisional*), the backpack's rotations `hero_backpack_last_first`
0x4DBDB0 and `hero_backpack_first_last` 0x4DBE10 (named), `swap_manager_close` 0x5AED20, and
`swap_manager_proc`'s mouse move (0x5B068B to 0x5B074E) and its press cases' tests of
`held_artifact` (`docs/exe/map.toml`).

- **The army's press** (the left button, nothing held: the proc's test 0x5B01A9): nothing selected
  (the manager's +0x58 set), a stack of the viewer's hero is selected (+0x48 side, +0x50 slot; a
  hot seat the viewer's team, a network trade +0x5D) and **both** Splits enabled (103 and 104,
  0x200/6 with 0x4008) for the current player's hero; an empty slot or another's nothing. With one
  selected: the same slot its creature dialog (`creature_dialog` at (119, 20), modal, Dismiss
  offered while that army holds another stack, 0x5AF43A); else a selected stack whose hero is not
  the current player's nothing (0x5AF46C); in the split mode (0x6A3D08) or with Shift, an empty
  slot or one of the same creature: the split mode off, then for a target hero of the viewer's the
  split dialog of both slots **with both flags 1** (0x5AF57A; the bounds of §6.2's `bounds`); else
  `swap_army_move`: a target of the same creature takes the stack whole unless its army holds no
  other (a merge, the counts added in place), within one army `army_swap_slots` (a move or a
  swap), into the other army never a hero's last stack into an empty slot and onto a stack only of
  the viewer's hero (a team-mate's empty slot alone). Every second press resets the selection
  after it (`swap_selection_reset`: nothing selected, the split mode off, both Splits disabled,
  morale and luck drawn again), a refused move and the view included. The engine's `Move`, `Split`
  and `Dismiss` do each (ADV-ARM-001 to -003: the same refusals).
- **The frames** (`swap_army_frames`, no item: `TradeSel.pcx`, the manager's +0x3C, 36 × 36,
  drawn over the screen at (65 + 36 × slot, 129), the visited's 418 right): nothing without a
  selection; out of the split mode the selected slot's; in it every other slot of both armies that
  is empty or holds the selected creature. Called at a left press's end and at Split's click only:
  a whole redraw without it (an arrow's click, a right press's question's yes) leaves the stack
  selected with no frame (MCL-Q209; play draws it again since T9, §6.57); under a modal dialog the frames stay as drawn (the split
  dialog over the split mode's).
- **The artifacts** (the left button): a worn position's press with nothing held: an empty or
  locked position nothing; **positions 16 and 17** (the Catapult's, the book's) "This item can't be
  traded." (GENRLTXT 22) in an OK box, centred (0x5AF7B6, by position); a hero not the viewer's
  nothing; else picked up (`held_artifact` and its second word, `hero_remove_artifact`, the refresh,
  the cursor the artifact's, the selection reset). With one held (the right button nothing): a
  position `hero_can_replace_artifact` refuses nothing; *a campaign's Grail refusal not built*
  (0x5AF7F0, GENRLTXT 762); an empty position equipped **with no owner test**, an occupied one of
  the viewer's hero swapped (its artifact held after), each in SoD with the hero screen's
  `combination_prompt_after_equip` (§6.13), the selection reset after. A backpack place's press:
  the place is the backpack's index (the arrows rotate the array); with nothing held its entry
  picked up (the later ones down, `hero_remove_backpack_artifact`; **no selection reset**); with
  one held `hero_give_backpack_artifact` at the place on that side's hero, no owner test (refused:
  `backpack_refusal_text` in an OK box, centred, still held). Both sides' positions lit by
  `swap_worn_refresh` (frame 144 over the layers, §6.12) for the hero each lies on.
- **While held** the presses but the worn positions', the backpack's and Split's do nothing (§6.17;
  a right press shows Split's text alone) and **the hover writes** (`swap_screen_hover` has no test
  of it, unlike the hero screen's).
- **The buttons' clicks** (`swap_button_click`, 0x200/13, an artifact held or not): Split (either)
  the split mode on, the refresh, the window drawn whole, the frames; an arrow its side's backpack
  rotated (99, 100 the last first; 101, 102 the first last: the hero screen's rotations), that
  backpack drawn again and the window drawn whole, **no refresh** (the buffer kept) **and no
  frames**; a Quest Log `quest_log_open` for the viewer's hero (unplaced, `MCL-STUB-103`); OK (and
  its Enter) the close.
- **The close** (`swap_manager_close`): a held artifact given to **the visitor**, whichever hero it
  is off (`hero_give_artifact` with its question's and goal test's flags clear: the hero screen's
  give-back, §6.13; MCL-Q211: in play it stays where it was picked up since T9, §6.57).
- **Observed** (the recordings): every left press's end draws the window whole, and the chat's edit
  300 (the last item, the status line's picture over it) covers the status line's text until a
  mouse move over another item draws items 122 and 123 again; the modal creature dialog's run draws
  the screen under it whole too, the split dialog's and a box's not (MCL-Q210). So after a press
  the line shows empty while the mouse stays on the pressed item (play keeps the text since T9, §6.57).
- **Ours** (*provisional*, the agent's): the hero screen's parts made shared and called, not
  copied: what shows over a screen takes its inputs by `hero::Child`'s own methods (`press`,
  `release`, `key`, `key_up`, `typed`, `moved`, each a `hero::Done`); `hero::Held::worn`,
  `carried`, `swapped`; the questions `hero::Asked` (each command naming its hero: `commands`,
  `pending`); `hero::rotation`, `framed`, `army_click`, `asked_after`, `refused`,
  `worn_shown`. `meeting::Open`: the selection and split mode, the frames drawn (a snapshot, as
  the original's pixels), the artifact held off a side's hero, the question's yes, the
  combinations' memory (`with_combinations`), the status line's cover; `press` takes Shift,
  `release` the buttons' clicks; `Answer::Command`, `Commands`, `Refresh`, `Close`; `Opening::View`
  and `Split`; `Open::update` after the host's command or read. The layout's `[meeting]`
  `selection`; `meeting::SELECTION`. `h3-map-client`: `crate::held`'s reads between two heroes
  (`takes_onto`, `refusal_onto`, `back_to`, `give_back_to`), `h3-map-view meeting` playing each
  command in the engine in-process, its after-state (`left army`, ..., `cursor`), `--pointer`,
  `--shown`, `sclick:`; `h3map.py meeting` the original's records after the inputs, `closed`.
- **Recorded:** fifty-five recordings (`clients/map/meeting/set.toml`, the situation
  `meeting-parts` new), **every one exact** (0 pixels, both heroes' armies and artifacts and the
  cursor after the inputs the original's): the select, the moves, swaps and merges within and
  across, the refusals of a lone stack, the split mode (either Split), the split dialog by the mode
  and by Shift and its OK, the view with and without Dismiss and the dismissal, the pick-ups, drops,
  swaps and refusals of both kinds of place, the Catapult's and the book's box, the backpack's
  refusal, the hover while held, the arrows (one held), the frame lost at an arrow's click, the
  drop's question with its yes and no, the Angelic Alliance's disassembly, OK's and Enter's close
  with and without one held; eleven first differed in the status line alone (the cover, above).

## 6.19 The meeting with an ally's hero (M6 T4b3b, read 2026-12-10)

Taken whole by the user at its start (2026-12-10). Read: the owner tests of `swap_army_click`
0x5AF2B0 (the first press 0x5AF39E to 0x5AF57F, the split's 0x5AF537), `swap_army_move` 0x5B0DA0,
`swap_worn_click` 0x5AF590 (0x5AF88D, 0x5AF91A), `swap_backpack_click` 0x5AF990 (0x5AFBCE) and the
portraits' (`swap_manager_proc` 0x5B00BE); the colours' message of `swap_manager_open` (0x5AE7C9
to 0x5AE7E9) with `viewing_player` 0x4CEA20, `dialog_send_to_items` 0x5FEDE0 and
`dialog_picture_message`'s subtype 13 (0x4505B6 to 0x4505DE); the creature dialog's colours
(`creature_dialog_create` 0x5F3CE6 to 0x5F3D0C) (`docs/exe/map.toml`).

- **The owner test** (every one above): the hero's owner the viewing player (outside a hot seat
  `local_colour` 0x699554, Red in the harness's games; a network trade's +0x5D not followed). An
  ally's hero takes gifts and gives nothing:
  - **the army**: its stacks are not selected (a first press on one resets the selection); a
    selected stack of the visitor's goes into its empty slot (a move) or **merges onto its own
    creature** (`swap_army_move` merges before any owner test: the engine's gift, MCL-Q212; a
    lone stack neither); onto its other creature nothing; the split mode or Shift onto its empty
    slot or its own creature turns the mode off and opens **no split dialog** (0x5AF537), nothing
    moves; each second press resets the selection;
  - **the artifacts**: its worn and carried ones are not picked up (a plain return, the selection
    kept); one held goes onto its empty worn position (`hero_can_replace_artifact`, no owner test)
    or into its backpack at the place (`hero_give_backpack_artifact`, no owner test); onto its
    occupied position nothing, **still held** (0x5AF91A);
  - **its boxes**: a stack's right press its creature dialog held (no owner test), **in the
    ally's colours** (`creature_dialog_create` passes a hero's owner's, the viewing player's
    without a hero: recorded, `ally-rpress-army`; the map's summary said the viewing player's,
    the same for an own hero); a worn artifact's its box (no owner test); a carried one's nothing
    (0x5AFBCE); its portrait nothing by either button; its morale's, luck's, skills' and
    primary skills' boxes as an own hero's, from its facts (T4b3a);
  - OK's close gives a held artifact to the visitor: only an own one can be held (play: §6.57);
  - its backpack's arrows turn it (`swap_button_click` 0x5B10D0 has no owner test): in play in the
    window alone (§6.54).
- **The background's colours** (a harmless display quirk, built): the viewing player's colours go
  to the items of id 0 newest first until one takes them; the arrow `trarrowr.pcx` (id 0, added
  after the background, §6.16) takes them (its picture's subtype 13 answers 1) and has no player
  colours, so the background shows `trade2.pcx`'s own (blue) at every meeting with an ally
  (recorded: `ally`). Whether a cached `trade2.pcx` keeps colours an earlier screen gave it is not
  read. **In play the background takes the viewing player's colours there too** (MCL-Q215 (b), the
  user, 2026-12-22; `layout`'s `Bugs::Fixed`), the recordings keep the original's.
- **Deviations**: MCL-Q212 (the user's): the merge onto the ally's same creature played as the
  original's (the engine's `Move` a gift, `cross-lane`). **MCL-Q213** (the user's, deliberate): no
  combination question on an ally's hero: a right press on its worn combination or on a part of a
  set it wears whole shows the artifact's plain box (the original asks the disassembly or the
  assembly, GENRLTXT 733 with the combination's picture: observed once, the Sea Captain's Hat with
  the necklace worn), and a gift that completes its set asks nothing and remembers nothing (the
  original asks, `combination_prompt_after_equip` from 0x5AF88D: observed once, the Angel Feather
  Arrows onto the third misc position by the bow and the bowstring); the engine refuses the
  assembly and disassembly on an ally's hero. Not recorded. **MCL-Q214** (answered (a), the user, 2026-12-22: gifts alone, the taking exploitable; not built): in a
  hot seat the original's test takes the viewer's team, so a team-mate's stacks and artifacts
  could be taken; the engine refuses every take from an ally (GAM-TEM-003), so ours treats every
  ally's hero as gifts-only.
- **Ours** (*provisional*, the agent's): `h3_map_view::hero::met` (an ally's hero met at the open
  meeting: its details, army and facts from `HeroInfo`; no list, quick views nor Dismiss, the
  formation loose and the tactics flag off; the body shared with `hero::of` through `Whose`);
  `meeting::of` takes it for the visited hero; `meeting::Open`'s owner tests (`own`, unchanged
  since T4b2b) with MCL-Q213 in `pressed` (the plain `artifact_box`), `right_asked` and
  `drop_worn` (an ally's `dropped` ignored); the background left uncoloured with an ally
  (`layout`); `meeting::child`'s creature dialog in its hero's owner's colours;
  `creature::own_army` an ally's army (`HeroInfo::army`), `alliance_worn` by the stack's hero's
  owner (an ally's met hero's details alone: its owner's other heroes are not the viewer's; since T9
  their Alliance read back from the stacks' morale, §6.57).
  `h3-map-client`: `army::listed` an ally's army, `meeting`'s after lines read in the ally's
  owner's view once the screen closed (its details the owner's then). `h3map.py meeting`: the
  visited hero the hero beside the visitor that way (`meeting_visited`); the situation
  `meeting-ally` (Blue on Red's team, Tan's hero of another far off: TRAPS).
- **Recorded:** twenty-six recordings (`clients/map/meeting/set.toml`'s `ally*`), **every one
  exact** (0 pixels, both heroes' armies and artifacts and the cursor after the inputs the
  original's): the opening, hovers over its stack, worn and carried artifact and the arrow, right
  presses on its stack, ring, carried artifact (nothing), Split and morale, left presses on its
  portrait and stack (nothing), a stack given into its empty slot, merged onto its Pikemen,
  refused onto its Centaurs, the visitor's lone stack refused into an empty slot and onto its
  own creature, the split mode and Shift onto its empty slot and Shift onto its own creature (no
  dialog), its worn and carried pick-ups (nothing), a ring given onto its empty ring, refused on
  its occupied one (still held), given into its backpack, OK's close with it held; two first
  differed (the background's colours and the creature dialog's, above). The set's 110 earlier
  recordings drawn the same.

## 6.20 The meeting in play (M6 T4b4, 2026-12-10)

Taken whole by the user at its start (2026-12-10; offered: the artifacts' moves in play cut off).
Nothing new read: the screen is T4b1 to T4b3b's (§6.16 to §6.19), played as `h3-map-view meeting`
plays it (`crate::meeting`'s host), through the session. No engine change.

- **Ours** (*provisional*, the agent's):
  - **Asked as a window:** `Notice::Meeting` joins the windows play hosts in place of their
    notice (`paint::hosts_window`, `Question::window`: the timeline asks the OK's answer at once,
    the map still under the window); the answer path hosts `HostedWindow::Meeting` (its visitor)
    while the session's decision is the meeting, then answers the decision's `Close` as the
    notice's OK did (`notice::closing`); the status window after it shows the visitor's army
    from the session's view and its facts from the engine's.
  - **The client:** `crate::meeting_play::Hosted` over `meeting::Open`, drawn with the hero
    screen's `hero_play::Fixed` (`no_dismiss` set, for its portraits' screens): each command (a
    stack's move, split or dismissal; an artifact's move; an assembly or disassembly) the
    session's `manage`, the screen laid out again from the session's view after it
    (`Open::update`), taken or refused; a box, the creature dialog (held or modal) and the
    split dialog by `meeting::child`; a portrait's hero screen (`hero_play::HeroScreen`) over it,
    the inputs its own until it closes, then `Open::refresh` (by the button that opened it) and
    the mouse's move at the pointer (followed under the hero screen); OK and Enter close it.
    Report lines as the army dialog's.
  - **The held reads** (the `Host` seam's G read, `MCL-STUB-106`): `Host::artifact_held(player,
    (off, onto), held)`, the hero screen's read made of two heroes: the one the artifact is off
    and the one it is dropped on (`held::read` over `takes_onto`, `refusal_onto`, `back_to`):
    the view as if it were off `off`, `onto`'s positions that take it, `onto`'s backpack's
    refusal and where it goes given to `onto`. None for an `off` not the player's own (now by
    the view's owner: a met ally's hero has facts, T4b3a) or an `onto` whose facts the view does
    not show (another player's hero, but an ally's met at the open meeting). The hero screen reads
    `(hero, hero)`, as before; `HotSeat::artifact_held` and `window::Session::artifact_held` take
    the pair.
  - **The switch:** `meeting::Open::with_artifact_moves` (the hero screen's): without it (a
    session that reads none, a server's) the pick-ups and the backpacks' arrows take nothing; the
    Catapult's and the Spell Book's box and a right press's combination question stay.
    `h3-map-view meeting` keeps it on (its recordings unchanged). With an artifact held play lays
    both heroes out from two reads, one per hero dropped on (the view the visitor's read's): each
    side's lit positions (its own position on the hero it is off), its refusal and, in SoD, each
    drop's question (`hero::dropped`).
  - **The memory** (§6.13): the screen opens with the session's combinations; a portrait's hero
    screen opens with the meeting's (given to the session first), the meeting takes the session's
    back at its close. OK's close gives a held artifact to the visitor by the engine's move to
    the place the visitor's read gives (`held::give_back_to`) and remembers the combination it
    completes there (`hero::given_back`: the same `hero_give_artifact` as the hero screen's
    close, §6.14; not recorded), in the original's profile alone since T9 (§6.57); then the session
    keeps the memory.
- **Played:** `clients/map/games/meeting.window.txt` on `meeting-pair`'s map with
  `--drawn-cursor`: the Knight's walk east onto the Ranger, the meeting hosted over the map, the
  Pikemen moved into the Ranger's empty fourth slot, the helm picked up (on the cursor, both
  heads lit) and dropped on the Ranger's head, the Knight's portrait's hero screen (Dismiss
  disabled) and its Exit, the OK (the decision's `Close`), the map again; four commands, 47 of 47
  frames read back exact, 47 of 47 changes the headless loop's (46 of 46 each after merging
  `master` at E24 M8 T5b1: run to run).
- **Left:** a meeting with an ally's hero not played (its screen recorded, §6.19; the reads take
  it: `hot_seat`'s test).

## 6.21 The spell book on the map, drawn with its boxes (M6 T5c1, read 2026-12-10)

T5c cut in two by the user at its start (2026-12-10; three offered): **T5c1** the book on the map
drawn as it opens from both buttons, its turns, hover lines and keys, its boxes and its right
button's boxes, all recorded and compared; **T5c2** the book in play through the `Host` seam's
`GameQuery::Book` (the cast button and C, the hero screen's Spell Book; `MCL-STUB-104` lifted).
The damage line of a damage spell's text: **the engine's** (the user's choice over the client's or
a stub): `GameAnswer::Book`'s `BookSpell::damage`, protocol v138 (`cross-lane`: `h3-battle`'s
`caster_damage`, `h3-game`'s `BookSpell`, `h3-protocol`; GAM-SPL-002). Read: `spell_book_proc`
0x59D040's presses and right button, `spell_book_dialog` 0x59BDF0's opening by kind (0x59C7A4 to
0x59C8A0), `spell_book_text` 0x59BAA0's damage (0x59BCB3 to 0x59BD3E), the hero screen's Spell
Book (`hero_screen_proc` 0x4DDE59 to 0x4DDE9D); the cast button's opening was read at M4 T2d3
(§5.8 of `E24-design.md`), the book's dialog, page, keys and moves at E17 M5 T3a (`E17-design.md`
§7.17, `h3_ui::book` since T5a).

- **Two kinds on the map.** The cast button (`adventure_cast_open` 0x41C2F0, command 8 or C's key
  up) opens the book with the selected hero, no other hero, **kind 1** and the hero's ground
  (`hero_tile_spell_field`), modal, its answer cast (T5d, T5e). The hero screen's Spell Book (worn
  position 17's left press, `hero_screen_proc` 0x4DDE76) opens it with the screen's hero, no other
  hero, **kind 2** and that hero's ground, modal over the hero screen, its answer ignored: the
  book from the hero screen never casts. The battle's is kind 0 (E17).
- **The opening by kind** (0x59C7A4; the memory 0x684B40 to 0x684B48: the page, the remembered
  bookmark 0 combat or 1 adventure, the hero, which a new hero resets to −1, and the tab
  0x6A34F4): kinds 0 and 1 take their own bookmark (combat, adventure); when it is the remembered
  one, with the remembered tab and page, else all schools (tab 15, `SpelTab.def` frame 4) at page
  0, and remember it. Kind 2 takes the remembered bookmark with its tab and page; a new hero's (−1)
  the adventure bookmark, all schools, page 0, remembered as adventure. A bookmark's press or key
  remembers it (0x59D5D4: combat 0; adventure 1). So the hero screen's book shows the combat
  bookmark again after the battle's or a turn to it, the cast button's never.
- **The page and the rest** read no kind (`spell_book_page` 0x59C9A0 reads only the bookmark +0x74
  and the ground +0x6C and other hero +0x68 for the masteries and costs): the dialog, the shadow,
  the ribbons, the greyed spells above the mana, the corners, the tabs, the status line's hints
  and the keys are the battle's (§7.17 of `E17-design.md`), with the map's ground and no other hero.
- **A left press on a place** (0x59D3E3): with the kind's own bookmark (kind 1 and the adventure
  bookmark; kind 0 and the combat one) the cost test: `hero_spell_cost` with no other hero and the
  ground at most the hero's mana returns the spell (the book closes; T5d), else **GENRLTXT 207**
  formatted with the cost and the mana (`%d` twice) in an OK box (type 1) without a picture. Any
  other press (the cast button's book on the combat bookmark; **every** press of the hero screen's
  book) shows the spell's **whole text** (`spell_book_text` without the hint flag) in an **OK box**
  (type 1) **with the spell's picture** (component 9, `spellscr.def`, the frame the spell).
- **The right button** (flag 0x200 of the message's +0xC, its type 0xC or 0xE; 0x59D076): over a
  place the same text and picture in a **held box** (type 4, no buttons, gone at the release);
  over the corners (234, 235), the bookmarks (232, 231), the tabs (226 to 230), the points (233)
  and the close (0x7801) their `spell_book_hints` 0x6A52D0 record's **second** text (`Help.txt`
  records 450 to 460's long text) in a held box without a picture; nothing elsewhere. Both kinds.
- **The spell's whole text** (`spell_book_text`, the hero given): its description at the hero's
  mastery on the ground (SPTRAITS' column by mastery, the record's +0x78 + 4m); for a spell with
  the damage flag 0x200 (15 to 26, 57, 77) GENRLTXT 344 formatted with the damage appended:
  `hero_spell_damage_bonus` 0x4E5760 (no stack) of `power × factor (+0x30) + effect[mastery]
  (+0x34)`, the power the hero's +0x478 as a signed byte held to 99 and to at least 1: the engine's
  `BookSpell::damage` (GAM-SPL-002, v138).
- **Ours** (*provisional*, the agent's):
  - **`h3_ui::book`** (common; the battle's behaviour unchanged: `Book::open`, `Book::click`,
    `Open::new` are kind 0's): `Opener` (`Battle`, `Cast`, `HeroScreen`: kinds 0 to 2) and its
    `own` bookmark; `Book::opened` (the opening by kind and the memory, the existing `Memory`
    whose `last` `None` is the new hero's −1), `Book::click_by` (a place on the opener's own
    bookmark cast or refused, any other described), `Open::opened` and its `opener`,
    `Open::help` (`Help::Spell` over a place, `Help::Text` of the eleven other items' second
    texts by id: `book.help.*`, `Help.txt` 450 to 460's column 1), `Open::spell`, `whole_text`
    (the description, then `book.damage`, GENRLTXT 344 with the damage). The catalogue's keys
    `book.help.*` and `book.damage`.
  - **`h3_map_view::book`**: `facts` (the engine's `BookSpell`s as the layout's schools order
    them: each spell's level, schools and kind the rules', its name and description at the
    mastery the catalogue's by the spell's handle as its original number, the map's
    convention; the school masteries the hero's magic skills `<school>_magic`, as
    `hero_best_school` reads them; the points the view's); `Book` (the open book, its layout, the
    damages, a box over it: `Over::Told` modal, `Over::Held`), its inputs (`moved`, `press` by
    either button, `release`, `right_release`, `key` by the scan code `key_of`, the battle's
    0x59D1B4, `key_up`), `Answer` (`Closed`, `Cast(spell)`, `Open(Told, Style)` for the host to
    lay out, `give`), `draws`, `boxes`. The boxes are the hero screen's `Told`: GENRLTXT 207 a
    plain one; a spell's text with the picture (type 9, the spell), centred; the help plain.
  - **The map's key table**: `Command::Book(book::Key)` in its own `Context::Book`, the battle's
    names and keys (`book-close` …); used by play from T5c2 (the window's map context never
    gives it).
  - **The hero screen** (`hero::Open`): `with_spell_book(memory)` makes the Spell Book's press
    `Answer::Open(Opening::Book)`, answered by `open_book(facts, …)` (kind 2); while it shows
    every input is the book's (a press's box comes back as `Opening::Told`, given with `give`),
    its draws and box after the screen's; `book_memory()` for the host to keep. Without it (play)
    the press shows nothing (`MCL-STUB-104` narrowed to play).
  - **The viewer**: `h3-map-view book` (the cast button's book of the situation's hero, the
    engine's `book_spells` in-process through the wire's `BookSpell`; `key:c` with the book
    closed opens it again; `cast <spell>` at a cast) and `h3-map-view hero`'s Spell Book
    (`--input click:` on it; the book's keys `key:a`, `c`, `left`, `right`, `up`, `down`); both
    print the book's `book`, `places`, `mana` and `book-status` lines. The layout's `[book]` the
    battle's copied into `clients/map/layouts/adventure.toml` (`AdventureLayout::book`).
  - **The harness**: `h3map.py book` (`map/book/set.toml`, C pressed on the map); the hero set's
    entries `book-*`; the book shown while its vtable is the topmost dialog's or the one under it
    (+0xC); its places (+0x7C) and a cast (its answer +0x38, or the target dialog on top)
    compared.
- **Recorded:** thirty-two recordings, **every one exact** (0 pixels inside the boxes, the boxes,
  the book's places and a cast the original's). From the cast button (`clients/map/book/set.toml`,
  23, the situations `book-caster`, 20 points, and `book-poor`, 10): the opening (adventure, all
  schools, page 0), a place's and a tab's hint, the fire tab (its emblem), the combat bookmark
  (Magic Arrow under fire's ribbon: `hero_best_school` by the magic skills), its second page, the
  keys (C, the arrows, Down and Up round the tabs, A), Dimension Door paid (the book closed on 8,
  its target dialog on top: the answer +0x38 set to −1 as it opens, so the harness names the cast
  by the target dialog's vtable), GENRLTXT 207 over 10 points, Magic Arrow's whole text with its
  damage line (Sorcery's) and Bless's without, the right button on a place, a damage spell, both
  corners, a bookmark, a tab, the points and the close, the memory (closed on the combat bookmark:
  C's reopening adventure at all schools, page 0; closed on the adventure fire tab: kept) and the
  close. From the hero screen (`clients/map/hero/set.toml`'s `book-*`, 9, `hero-book`): the
  opening over the screen (its box after the screen's), a hint, the combat bookmark, every press a
  text (Dimension Door's over the points' limit, Magic Arrow's damage), the right button on a place
  and a tab, the memory (the combat bookmark kept after the close area and the Spell Book again)
  and the keys. No oddity of the original met (no question). The book's shadow, outside its box,
  is not compared (ours alone on black).

## 6.22 The spell book in play (M6 T5c2, 2026-12-10)

Taken whole by the user at the cut (2026-12-10): both openers in play, the cast button (and its
hotkey C) on the map and the hero screen's Spell Book, `MCL-STUB-104` lifted; a place's press that
answers a cast closes the book as the original's does, play's report naming the spell, **nothing
cast** (`MCL-STUB-107`, lifted by M6 T5f); **one memory** per play session shared by the map's two
openers, its link with the battles' book not built (`MCL-STUB-108`: the original's 0x684B40 is one
with the battles', so the hero screen's book after a battle shows the combat bookmark; play's
battle book in `h3-view` keeps its own). Read again: `adventure_cast_open` 0x41C2F0 (§5.8): with
no hero selected (the player record's +4 at −1, 0x41C31D) the command ends at once, nothing
drawn, no book; it tests no spell book (a hero without one opens the book with the spells it
has). No engine or protocol change: `GameQuery::Book` (v135, v138) answers both.

- **Ours** (*provisional*, the agent's):
  - **Asked as a hosted window:** `Hosted::books` (play's window sets it with the hero screen's
    sources); the cast button's command (`Loop::cast_open`) in play with it: no hero selected,
    nothing (the original's end; the button is disabled then but for `Buttons::left`); else the
    opening's steps as a recording's (the hero lifted and centred, the view drawn and shown, the
    adventure cursor), then `Loop::book_asked` (`BookAsked`: its millisecond and the hero's place
    in the kingdom's list) unless the host closed the one asked at that millisecond; the map
    under it runs the tick alone (`under_dialog`) until `Loop::close_book`, whose `Closing` is
    the hero screen's (the map's whole redraw at the close, the arrow at the mouse; the
    original's dialog manager restores the same pixels). Without the flag the spell book's
    notice, as before.
  - **The session:** `Session::book(hero)` (`GameQuery::Book` through the hot seat's or a
    server's `ask`, without waiting as the hall's offer: none while the answer has not come);
    `Session::book_memory` and `keep_book` (play's `Kept::book`: one per play session, every view
    and player, as the original's one global).
  - **`crate::book_play::Hosted`:** the cast button's book (`Opener::Cast`) over the map through
    `dialogs::host`: its facts asked as it opens (a server's polled at the host's passes,
    `Dialog::waits`; "no book" closes it, told), its pictures decoded at the opening and after
    every answer that can draw a new one (a turn's ribbons, a box); the window's mouse; its keys
    by the window's table (`Context::Book`, and while an OK box shows over it the box's
    `Context::Message`; `h3_map_view::book::scan_of` back to the original's scan code); its boxes
    the hero screen's (`crate::hero::told_box`); the cursor the book's (`crdeflt.def` frame 1 over
    an item, 0 elsewhere: `Dialog::cursor_frame`), the default arrow under an OK box, none under
    a held box. `Answer::Cast` closes it with the report's `closed on spell <n>, not cast`.
  - **The hero screen** (`hero_play::HeroScreen`, so the army dialog's and the meeting's
    portraits' screens too): opened `with_spell_book(session's memory)`; the Spell Book's
    `Opening::Book` asks `Session::book` (polled by `HeroScreen::tick`, a press or a key before
    the answer drops it), then `open_book` (kind 2); the book's keys by the same table; the memory
    given back at every close (Exit, Dismiss, an error).
- **Played:** `clients/map/games/book.window.txt` on `book-poor`'s map with `--drawn-cursor`: C
  opens the cast button's book over the map (adventure, all schools, page 0), Fly's hint, the
  fire tab and all schools again, Dimension Door over the 10 points (GENRLTXT 207's box, Enter),
  C the combat bookmark, Right its second page, A the adventure one, Summon Boat paid (the book
  closed on spell 0, nothing cast); C again (adventure, all schools, page 0), the fire tab,
  Escape; the hero list's slot's screen, its Spell Book (the book on the adventure fire tab the
  cast button's left: the one memory), the combat bookmark, Magic Arrow's text with its picture
  and its damage line (an OK box, Enter), the book's close, Exit. 61 of 61 frames read back
  exact, 61 of 61 changes the headless loop's (73 of 73 made afresh the same).
- **Left:** the cast itself (`MCL-STUB-107`, T5f); the memory's link with the battles' book
  (`MCL-STUB-108`; built 2026-12-28 by the client lane: the hosted battle takes the session's memory,
  `window::Setup::book_memory`, and gives it back, `Hosted::book_memory`; the map's book names its hero by
  its number, the hero type, as the battle's does); a book asked of a server played only by `play`'s test (`Session::book` polled).

## 6.23 The casts without a target: what the book's close shows (M6 T5d1, read 2026-12-11)

T5d cut in two by the user at its start (2026-12-11; three offered): **T5d1** every case that
shows only the book's close and a box (this section), **T5d2** Town Portal below Advanced with
`hero_relocate`'s drawing. Read again on M4 T2d3's reading (§5.8): `adventure_cast_open`
0x41C2F0's tail, `adventure_spell` 0x41C490's cases 6 and 7, `summon_boat_cast` 0x41C8A0's
exits. Every box here is `message_box` 0x4F6570 with `edx` 1 (an OK box) and no picture (each
picture argument −1); the hero's name is written into the text by `c_sprintf` where the text
has one (GENRLTXT 334, 337).

- **The order after the book's close** (a place's press answers the spell; `adventure_cast_open`
  0x41C3C4 on): `hero_special_ground` 0x4E4EC0 of the hero's tile: 21 (Cursed Ground) with the
  spell's level (spell table +0x18) above 1: GENRLTXT 748's box; 33 (an anti-magic garrison,
  the hero in or on it): GENRLTXT 685's; otherwise `adventure_spell` with the spell. Then, in
  every case, `status_window_choose` 0x415DE0 (1, 1, 1). A refusal here is free and draws
  nothing but the box. The book itself refused a spell above the hero's points before (§6.21).
- **Fly** (case 6, 0x41C6B8): in a boat (hero +0x105 bit 18, 0x40000) GENRLTXT 193's box, free;
  Fly on already (+0x112 not −1) or Angel Wings (72) worn (`hero_wears_artifact` 0x4D91F0):
  nothing at all, free (no box, no sound); else the spell's sound (`play_sound_file`, spell
  table +0x4), `hero_cast_fly` 0x4E59A0 (the level, the cost spent from +0x18 and the hero
  list's slot redrawn for a human: its own redraw, not `hero_spend_mana`'s), `manager_clear_50`,
  the sound waited for (`wait_for_sample`).
- **Water Walk** (case 7, 0x41C796): in a boat the two tests are skipped (0x41C7D8: cast and
  charged afloat); on land Water Walk on already (+0x116 not −1) or Boots of Levitation (90)
  worn: nothing, free; else the spell's sound, `hero_cast_water_walk` 0x4E5DD0 (the level
  alone), `manager_clear_50`, the cost spent by `hero_spend_mana` 0x4D92D0 (the slot shown
  alone, MCL-Q14's), the sound waited for.
- **Summon Boat** (`summon_boat_cast`, §5.8 for the boat's move and dissolves): the hero on
  water (its tile's terrain 8) GENRLTXT 334 with its name, free; no free water among the eight
  neighbours GENRLTXT 335, free; then the chance draw (`random_between(1, 100)` above the spell
  table's +0x34 by mastery: 50, 50, 75, 100): failed, GENRLTXT 337 with the name (to a human)
  and the cost spent (0x41CD71 to 0x41CDDF); passed with no boat found (`summon_boat_choice`
  null) at None or Basic (0x41CC00), or `create_boat` −1 at Advanced and Expert (0x41CC27):
  GENRLTXT 336's box (to a human) and `ret 4` at 0x41CD24, **nothing spent** (MCL-Q216: the
  survey and the engine charged it; the user had the engine fixed in T5d1).
- **The engine** (`h3_game::GameState::check_cast`, `cast`; `h3_adventure::CastError`,
  `CastFailure`) refuses in the same order (the points, the ground, the anti-magic garrison,
  the spell's own) and fails the same way, so each box has its engine answer, the map T5f plays
  through: `MapCastError::Ground` 748, `AntiMagic` 685, `Adventure(InBoat)` 193 for Fly and 334
  for Summon Boat, `Adventure(NoWater)` 335, `Adventure(AlreadyOn)` (the quirk `ADV-QUIRK-54`
  on, faithful) nothing; `CastFailed` `Chance` 337, `NoBoat` 336; Water Walk afloat accepted.
- **Recorded** (each twice under Wine, the timelines and the `[[cast]]` tables the same, every
  frame of both runs exact against the viewer, each with its own live part: the two runs'
  palette steps at 0 differ, design §5.8): `cast-fly` (Fly on land: the cost spent at the
  click, 24 lines, 7 screens), `cast-fly-wings` (Angel Wings worn: nothing; 24, 7), `cast-water`
  (24, 7), `cast-water-boots` (Boots of Levitation: nothing; 24, 7), `cast-boat-failed` (Basic,
  seed 7: the draw failed, GENRLTXT 337, the cost spent at the box's OK, 560; 29, 9),
  `cast-boat-none` (Basic, seed 1: passed with no boat, GENRLTXT 336, the mana 10 kept in memory:
  MCL-Q216's fix is the original's; 29, 9), `cast-boat-inland` (335; 29, 9), `cast-fly-cursed`
  (a Cursed Ground under the hero, 748; 29, 9), `cast-garrison` (the hero written on an anti-magic
  garrison's entrance, 685; 29, 9), and three in a boat boarded by a key's step first:
  `cast-fly-afloat` (193; 53, 20), `cast-water-afloat` (cast and charged; 50, 19),
  `cast-boat-afloat` (334; 53, 20). The ground's refusals come before the spell's own, every box
  at the click's millisecond with the default cursor's frame 0 at the click's point (the
  pointer's park after the click in the same millisecond read at the next poll), closed by
  Return; at the close the book's last cursor back and nothing after it (MCL-Q217), the redraw
  due since the book opened (two object steps). Fly and Water Walk cast or do nothing in the
  click's millisecond, the adventure cursor set back where the mouse manager last drew it, the
  loop's step after it. **Seen:** Fly's own slot redraw (`hero_cast_fly`) leaves the mana bar as
  `hero_spend_mana`'s does (MCL-Q14 again: `cast-fly`'s bar as at 0). Not recorded: the sound's
  wait (`wait_for_sample`; the recordings are silent, the viewer's sound knows no lengths, as
  §5.8 left it), Fly on already (a second cast: the silent case's path, as Angel Wings').
- **Built** (E24 M6 T5d1, *provisional*, the agent's choices): the harness's `[[cast]]` table's
  `told` (the first box's GENRLTXT record, `told_record`), its `spell` from the clicked place when
  a box holds the window manager's answer (`clicked_spell`) and its `mana` as the book opened
  (Fly's and Water Walk's spent in the click's millisecond); `live::Cast::told` (absent in
  `cast-boat*`'s tables: none). The viewer: `h3_map_view::casts` (`CastBox`: the seven boxes,
  their records, keys and texts, the hero's name in 334 and 337; `refused` and `failed`, the
  engine's `CastReject` and `CastFailure` as play receives them mapped to the same boxes or to
  nothing, for T5f; the keys `map.cast.*` and the battle book's `book.garrison`, `aim.cursed`),
  `Start::cast_boxes` (each cast's box laid out by the adapter, `paint::cast_boxes`), the
  timeline's `Loop::cast` (a box, `cast_told`; Summon Boat, `summon`; Fly and Water Walk,
  `cast_level`: their sounds `flyspell.wav` and `watrwalk.wav` in `[map.cast]`), `Told::Cast` and
  `cast_closed` (337's cost spent at the close, else refused), `spend_mana` (shared with Summon
  Boat's `cast_end`); refusals `Unplayable::Cast` (no box laid out, a charge its record does not
  take, a cost at another millisecond) and `Unplayable::Spell` (another record, a boat with a
  box, another spell). Found on the way: a box that empties the queue in an action's millisecond
  now keeps the latest pointer of the actions it drops (`Loop::run`; GetCursorPos at the next
  poll). Play unchanged (`MCL-STUB-107`, T5f). The engine (MCL-Q216): `GameState::cast` spends
  nothing after `CastFailure::NoBoat` (`SpellCast` still names the cost; no `HeroChanged`).

## 6.24 Town Portal's refusals below Advanced (M6 T5d2a, read 2026-12-11)

T5d2 cut in two by the user at its start (2026-12-11; two offered): **T5d2a** Town Portal's four
refusals (this section), **T5d2b** the cast that lands, `hero_relocate` 0x41D930's drawing (read
at its start: the hero list's selection, the sound, the view recentred, the hero hidden and its
tile written, `reveal_disk`, the whole view (8, 8, 592 × 544) saved, `adventure_full_update` and
`screen_dissolve` with −1 (33 ms steps), the sound waited for, the terrain's music, the minimap,
`view_draw_here`, `adventure_mouse_again`; Dimension Door's at T5e and the teleporters' later
share it). Read again: `hero_relocate_spell` 0x41D360's exits (read whole at E09 T73, survey
`E09-travel-grail.md` §2).

- **The order** (after the book's close and `adventure_cast_open`'s ground tests, §6.23: Town
  Portal is level 4, so Cursed Ground's 748 and an anti-magic garrison's 685 come first): the
  hero's movement points (+0x4D) below the local table [300, 300, 300, 200] by mastery
  (`town_portal_points_test` 0x41D3CF): GENRLTXT 126; no town whose owner is on the hero owner's
  team (the game's town list +0x21614, the team table +0x1F879; a neutral town never counts,
  0x41D474): 125; in a boat (+0x105 bit 18, 0x41D4F8): 136; then from Advanced the town list
  (T5e); below it the nearest town of the team by dx² + dy² from the hero's tile, the level
  dropped, the first on a tie (`town_portal_nearest_town` 0x41D626), and its visitor (town +0x10)
  not −1: 124 (0x41D7A1; no fallback to the next town). **But the caster is no visitor then**
  (found by the recordings, read after): `adventure_cast_open` lifted it (`mobilize_hero` with 0,
  0, 1, `hero_select` with b clear, `hero_hide` 0x4D76E0, which sets its town's visitor to −1 at
  0x4D77A5), so a caster in its own town (its nearest, at distance 0) is not refused: the cast
  lands on that town (T5d2b). The engine refused it: made the original's in T5d2b (MCL-Q218 (a),
  the user). The mastery is `hero_spell_mastery` with the ground's (§6.23's `adventure_spell`):
  Magic Plains or Earth's own ground lift it to Expert, so the recordings stand on grass.
- **Each box:** `message_box` 0x4F6570 with `edx` 1 (an OK box), every picture −1, the record's
  text as it stands (no `c_sprintf`: none of the four names the hero), shown only when the
  hero's owner is human here (`player_id_is_human_here` 0x4CE970), then `ret 4`: **free**,
  nothing drawn but the box; `adventure_cast_open`'s tail's `status_window_choose` (1, 1, 1)
  after it, as every cast's (§6.23). 126 is also Dimension Door's with no movement points left
  (`adventure_spell_cast` 0x41D090, T5e's).
- **The engine** (`h3_adventure::AdventureState::check_portal`: `portal_ready`, then
  `portal_destination`; TWN-TPT-001, -002) refuses in the same order after the game's points,
  ground and garrison (GAM-SPL-001): `SpellReject::NoPoints` 126, `NoTown` 125, `InBoat` 136,
  `Occupied` 124 (a hero on the nearest town's entrance: the original's visitor). From Advanced
  `Occupied` and `NotDestination` answer a target the dialog does not list (T5e); play never sends
  one (`legal_cast_targets`), so `casts::refused` maps `Occupied` to 124 at every mastery.
- **Recorded** (each twice under Wine, the timelines and the `[[cast]]` tables the same, every
  frame of both runs exact against the viewer): the hero Luna (an Elementalist, class 17: Wisdom
  and Fire Magic, mastery None on grass; 30 spell points) knowing Town Portal alone, the book's
  close at 300 and the box closed by Return (560): `cast-portal-tired` (the sequence's `points`
  299, a town of Red's out of sight: 126), `cast-portal-no-town` (Blue's town alone, in the fog:
  125; no box of the days left at day 1), `cast-portal-afloat` (boarded by the staging's walk,
  `seq-sail`'s, the points given back as 1500: 136; a key's step boards with the day's points
  taken, ADV-SEA-002, so the points' test would answer first), `cast-portal-occupied` (the nearest town, its entrance
  at dx² + dy² 34, visited by Red's Ranger walked in by the staging, a free town of Red's at 197:
  124, no fallback); 29 lines, 9 screens each. Each an OK box over the map in the click's
  millisecond, no picture, the record's text alone, nothing spent (`spent` −1, mana 30), the
  book's last cursor back at the close as §6.23's. **Seen:** the cast button's key up redraws the
  lists with the points memory holds (`mobilize_hero`'s), shown at the book's close: the
  sequence's `points`, written after the live part was read, show there (`cast-portal-tired`'s
  bar at 299, `cast-portal-afloat`'s at 1500). **Seen, not kept** (the reading's last clause
  wrong): the caster standing in its own town (walked in by the staging; `seq-cast-portal-in-town`,
  one run) is not refused: no box, the cast lands on the same town (the hero still on its
  entrance), 300 points and the cost 16 spent at 564 (264 ms after the click: eight 33-ms steps,
  `screen_dissolve`'s, not read), the hero screen shown then (the Return pressed meanwhile); so the
  town's visitor (+0x10) must have read −1 at 0x41D7B0 for the lifted caster's own town, the
  nearest (`town_portal_nearest_town`'s best starts at 0x7FFFFFFF): the lift's `hero_hide` cleared
  it (read by the session, the order's bullet). The engine's `Occupied` refuses that cast
  (MCL-Q218 (a): made the original's in T5d2b, with the landing).
- **Built** (E24 M6 T5d2a, *provisional*, the agent's choices): `h3_map_view::casts` `TOWN_PORTAL`
  (9) and `CastBox`'s four boxes `Tired` (126), `NoTown` (125), `OnLand` (136), `Occupied` (124),
  free, none naming the hero, their keys `map.cast.tired`, `map.cast.no-town`, `map.cast.on-land`
  and `map.cast.occupied` (GENRLTXT, no other key held these records); `refused` maps Town
  Portal's `SpellReject::NoPoints`, `NoTown`, `InBoat` and `Occupied` to them at every mastery
  (Dimension Door's `NoPoints` left to T5e). The timeline plays them through `cast_told` as §6.23's
  boxes (nothing else refuses spell 9 with a `told`; without one still `Unplayable::Spell`, T5d2b's
  landing), `Start::cast_boxes` and `paint::cast_boxes` unchanged. One change outside the boxes:
  `Loop::cast_open` takes the hero's points memory holds (`Loop::spend`: the recording's `points`)
  before the lift's lists redraw; a full `drawn` showed no other sequence moved. The harness's
  `told` (`told_record`) read the four records unchanged.

## 6.25 Town Portal's landing: `hero_relocate`'s drawing (M6 T5d2b1, read 2026-12-14)

T5d2b cut in two by the user at its start (2026-12-14; three offered: the landing then the fix,
the fix then the landing, whole): **T5d2b1** the landing below Advanced (this section), **T5d2b2**
the engine's fix (MCL-Q218 (a)) with `cast-portal-in-town` recorded on T5d2b1's landing.

- **The call** (`hero_relocate_spell` 0x41D85E, after the visitor test): `hero_relocate` 0x41D930,
  thiscall on the adventure manager, with the hero, the town's entrance packed, the spell's sound
  (the spell table's +0x4), a = 0, b = 1, c = 0. Read whole for these arguments and a human
  current player; the other paths only noted (a set: the hero hidden at 0x41DB81 and shown at
  0x41DC83, class 34; b clear: the network's view test for a computer, 0x41DA61 to 0x41DAC6;
  `view_shown` 0x6989C0 clear: +0x1EC 0 at 0x41DC70 and no drawing).
- **In order** (`view_shown` 1 on a human's turn, saved at entry and restored at the end):
  1. `map_message_send` (type 0x41B) and `hero_relocate_inner` 0x49CF50 (the turn record for
     Replay Opponent Turn: no rule's state, nothing drawn); the destination's map item kept (its
     terrain for step 9).
  2. `hero_select` 0x417B20 with (the hero, 0, 0, 1), the manager's +0x20C read just before: the
     hero put back on its tile (`adventure_hero_stop`; still the old tile) and lifted again (b
     clear: `hero_hide`, so an old town's visitor −1), the view's corner its old tile less (9, 8),
     the minimap drawn, the view drawn and the whole screen shown at once, the terrain's music and
     the ambient sounds for the old tile.
  3. The spell's sound (`play_sound_file`: its handle kept for step 8); `view_draw_here` with 0:
     the view at the old corner into the back buffer (the hero lifted, at its old tile), not shown.
  4. `path_cancel` (1, 1, 1): Move Hero disabled, the hero's destination (+0x35) −1, a shown path
     cleared, the view then drawn and shown.
  5. The view's corner the destination less (9, 8), its level the destination's (never clamped:
     centred); `underground_button_level`: the button drawn and shown at once when the level
     changes.
  6. The hero's tile written (+0x0, +0x2, +0x4: the entrance); `reveal_disk` 0x49D160 around it
     by `hero_scouting_radius` for the current player. **No `hero_show`** (a clear): the hero stays
     lifted (+0x20C 1, drawn as the selected hero by the moving hero's pass while +0x1EC), so the
     destination town's visitor (+0x10) stays −1 until the hero is put down
     (`adventure_hero_stop`: the next selection, a walk, a screen; E09's batch TWN-8-3 read each
     traveller its town's visitor after the next hero's selection).
  7. `screen_save_rect` (8, 8, 592 × 544): the back buffer's view, step 3's (the old corner);
     `adventure_full_update` with (0, 0): the whole screen drawn into the back buffer at the new
     corner (AdvMap.pcx, the buttons, both lists, the status window built by
     `status_window_choose` (1, 0, 0), the resource bar, the view, the minimap), not shown;
     `screen_dissolve` (8, 8, 592, 544, −1): the view's rectangle dissolved in eight 33-ms steps
     and shown, the rest of the screen left as it was shown (its changes wait for step 9's
     minimap and the tail's slot and status window).
  8. `wait_for_sample` on step 3's handle: none under the harness (T5d2a's in-town run spent the
     cost 264 ms after the click: the eight steps alone).
  9. `adventure_hero_stop` skipped (+0x20C was 1 at step 2: `adventure_cast_open`'s
     `mobilize_hero` lifted the caster); `ambient_sounds_at` the view's middle with 1; when the
     destination's terrain differs from +0x58, +0x58 set and `music_track_play`
     (`terrain_music_tracks`); `manager_clear_50`; `minimap_redraw` (1, 1, 0, 0, 0): the minimap
     at the new corner drawn and shown; `view_draw_here` with 0; `adventure_mouse_again`: the hint
     and the cursor of the tile under the mouse.
- **The spell's tail** (0x41D863 on): `town_heroes_learn_spells` 0x5BE030 with 0 on the town (its
  visitor +0x10, then its garrison hero +0xC); the movement points less 300 (200 at Expert, at
  least 0); `hero_spell_cost` (9, no army, the field) spent by `hero_spend_mana`;
  `hero_list_slot` (−1, 1, 1): the selected hero's slot drawn and shown; goal 10's test
  (`victory_town_visit_test` with the entrance). Then `adventure_cast_open`'s tail:
  `status_window_choose` (1, 1, 1).
- **The learning (MCL-Q219):** at the tail the traveller is lifted, not the town's visitor
  (step 6), so `town_heroes_learn_spells` with 0 finds the visitor −1 and teaches a garrison hero
  alone: by this reading the traveller learns nothing at the landing. The engine teaches it at
  the arrival (TWN-TPT-003 through TWN-GLD-005: E09 T73's reading had the hero the town's visitor
  at `hero_relocate`; the batch above tested no guild). T5d2b1's evidence run settles it (a
  destination whose Mage Guild holds a spell the traveller lacks, the book opened after the
  landing).
- **Shared:** Dimension Door (`adventure_spell_cast` 0x41D090) calls it with the same (0, 1, 0)
  (T5e); the monoliths, the Subterranean Gates and the whirlpools later.
- **Recorded** (twice under Wine, the timelines and the `[[cast]]` tables the same, every frame of
  both runs exact against the viewer): `cast-portal-lands` (`seq-cast-portal`'s Luna, Red's only
  town (30, 20) with a Fort alone, its entrance (28, 20) at dx² + dy² 425, the rows from 23 down
  unexplored from column 20; the book's close at 300, the pointer parked at (700, 300); 36 lines,
  14 screens). In the click's millisecond the view's corner (19, 12), the hero on the entrance
  (its facing kept), still lifted, the book's last cursor kept (the default one's frame 1), the
  screen as at any cast's close (`cast-boat`'s box at 300: step 2's selection shows nothing new);
  then the view's rectangle alone changing at 333 to 531 (seven steps; the palettes cycling on at
  400; the minimap, the lists and the status window as before); at 564 (264 ms after the click,
  as T5d2a's in-town run) the end at once: the minimap at the new corner, the points 1760 to 1460,
  the cost spent (30 to 14, `spent` 564) in the status window and the slot's movement bar (its
  mana bar as before, MCL-Q14), the adventure cursor, two objects' steps (the redraw due since the
  book opened, as Summon Boat's), the status bar still empty (the item under the mouse the one
  looked at last). The reveal: 21 tiles of rows 23 to 25 about the entrance (radius 5's disc).
  Not recorded: `cast-portal-below` (the other level): the harness puts no hero or town below (the
  lane's traps, "A situation's underground"), so its live part would lack the destination.
- **The evidence for MCL-Q219** (one run, not kept: `seq-cast-portal-guild`, `seq-cast-portal-lands`
  with the town's Mage Guild level 1, `bits = [3, 11]`; the book's screens kept by a scratch
  driver answering `Mem.spell_book` false, `Mem.book_spells` and the hero's learned spells logged):
  after the landing (C at 1500) the book's adventure bookmark listed Town Portal alone and the
  combat bookmark nothing (the hero's spells [9]); after the book's close (Escape) Space opened
  the town screen (Luna its visitor) and the hero's spells were [0, 9, 15, 27, 35, 41] (the guild's
  five); after its close (Return) the book listed Summon Boat and Town Portal, then Magic Arrow,
  Bless, Dispel and Shield. **Confirmed:** the traveller learns nothing at the landing, only at
  its next visit; the engine teaches it at the arrival (T5d2b2's fix).
- **Built** (E24 M6 T5d2b1, *provisional*, the agent's choices): the harness's `[[cast]]` table's
  `to` (the selected hero's tile when it is written, −1s without one) and `revealed` (the tiles the
  current player explored since the book opened, `newly_explored` over `Mem.explored_rows`: the
  landing writes the tile and reveals in the click's millisecond, its dissolve under way as the
  state is read); `live::Cast::to` and `revealed` (none in an earlier table); the tables'
  `[map.cast]` `relocate` (8, 8, 592, 544) and `town_portal` (`telptout.wav`). The timeline's
  `Loop::cast` gives Town Portal without a box to `Loop::relocate` (the click's millisecond:
  `lift` centred and a draw, the sound, `path_cancel`'s clear and draw, that screen kept as the
  dissolve's `before`, the hero's tile `to`, `centre`, `explore` of `revealed`, the facts' reach
  dropped (`walked`), the lists, the window, the minimap and the view drawn, a `Dissolving` over
  the view's rectangle at the cast's step, `Then::Relocated`; a level changed: `before` at the new
  level for the button, `Dissolve::from` the old view, not recorded) and `Loop::relocated` at its
  end (the cost's millisecond, else `Unplayable::Cast`: `Sound::select` at the new middle, the
  minimap, the objects' step, the adventure cursor and `moved` with the column forgotten, the
  points memory holds (`spend`: the recording's), `spend_mana`, `choose` with force, the actions
  given meanwhile). No `to` or a boat moved: `Unplayable::Spell`. Play unchanged
  (`MCL-STUB-107`, T5f).

## 6.26 Town Portal in the caster's own town; the arrival's learning (M6 T5d2b2, 2026-12-15)

- **The engine** (`cross-lane`, the user's answers MCL-Q218 (a) and MCL-Q219 (a)):
  `h3-adventure` `state/portal.rs`: `heroed(pos, caster)` ignores the caster, so
  `portal_destination` refuses `Occupied` only for another hero on the nearest town's entrance
  and `portal_targets` (from Advanced) lists the caster's own town. Below Advanced a caster on
  its own (or an ally's) town's entrance, at distance 0, lands on the same tile: `arrival` with
  from = to (a `HeroTeleported` from = to), the points and the mana spent. `h3-game`
  `town::travel::portal_arrival` teaches through `guild::learn_garrison`, the garrison hero
  alone (`learn` and it over `learn_by`), as the original's `town_heroes_learn_spells` with 0
  finds the visitor −1; the traveller learns at its next trigger (a `Revisit`,
  `TownCommand::Open`, a build). The Castle Gate's arrival unchanged. TWN-TPT-002, TWN-TPT-003,
  TWN-GLD-005 amended; the survey `E09-travel-grail.md` §2.1 and §2.4 corrected in a line each.
  No replay or bot report moved; `legal-travel-36` −2.2 % against `master` (the random games'
  course, the same functions).
- **Recorded** (twice under Wine, the timelines and `[[cast]]` tables the same, every frame
  exact, no masks): `cast-portal-in-town` (`seq-cast-portal-in-town`: Luna walked onto Red's
  town's entrance (14, 15) by the staging, a Fort alone; 28 lines, 7 screens). The book's lift
  moves the view to the corner (5, 7) at C's release (160); the landing keeps that corner and
  reveals nothing, but the view's rectangle still dissolves (`Loop::relocate` as T5d2b1 built
  it, no change); the cost at 564: points 996 to 696, mana 30 to 14.
- **Not kept:** `cast-portal-guild` (`seq-cast-portal-lands` with a Mage Guild level 1). After
  the landing the book opened at 1060 and Escape closed it at 1200 (the key's press); the
  harness writes that close as a `[[cast]]` with `spell = −1`, which `live` does not parse, and
  the timeline drops a book's input other than a click. Keeping it would need the book's close
  with no cast (its drawing read: the close redraws (288, 233) to (743, 292), the objects
  stepping there) and would still show nothing of the learning, since no screen is kept while
  the book shows (a second cast is out: 14 spell points left, the spell costs 16). Dropped
  (the agent's choice, *provisional*): T5d2b1's evidence run and the engine's tests carry
  MCL-Q219; the book's close with no cast (Escape) goes to T5f's play.

## 6.27 The casts with a target: Dimension Door's and Scuttle Boat's dialogs (M6 T5e part A, read 2026-12-15)

*Done (2026-12-15): read, built, the eight sequences recorded twice and exact, the checks
passed (the log's "M6 T5e (part A)"). Part B (Town Portal's town list from Advanced) next.*

T5e taken whole by the user at its start, cut by the session at its seam: **part A** Dimension
Door's and Scuttle Boat's target dialogs (this section), **part B** Town Portal's town list from
Advanced. Read again whole: `adventure_spell_cast` 0x41D090 (the door), `scuttle_boat_cast`
0x41CDF0, `door_target_create` 0x4916F0, `door_target_proc` 0x491900, `door_target_destroy`
0x491890, `scuttle_target_create` 0x491AF0 (inferred before: the door's with its vtable
0x63DBD8), `scuttle_target_proc` 0x491D00. Every box is `message_box` 0x4F6570 with `edx` 1 (an
OK box) and every picture −1, the hero's name written in by `c_sprintf` where the record has one
(338, 339).

- **Dimension Door, in order** (after the book's close and `adventure_cast_open`'s ground tests,
  §6.23: the door is level 5, so 748 and 685 come first): the movement points (+0x4D) not above
  0: GENRLTXT 126 to a human, free (Town Portal's record, §6.24); the mastery
  (`hero_spell_mastery` with the ground) and the day's doors (i8 +0x10D) at or above the spell
  table's count (+0x440 + 0x34: 1, 2, 3, 4 from None): 339 with the name to a human, free; then
  the target dialog run modal and destroyed; the tile the manager holds (`view_cell_tile`: the
  view's corner plus +0xEC, +0xF0) off the map or the window manager's +0x38 not 1:
  `minimap_redraw` (1, 1, 0, 0, 0), then 732 (to anyone), free; a hero in a boat (+0x105 bit
  0x40000) and a target not water, or on land and a water target (terrain 8): 71 to a human,
  then `minimap_redraw`, then **charged as a landing** (0x41D28D: A-52, `ADV-QUIRK-55`); else
  `hero_relocate` (the hero, the tile, the spell table's +0x4 of spell 8, `TELPTOUT.WAV` as Town
  Portal's, 0, 1, 0: §6.25's drawing). The tail: the points less 300 (200 at Expert), at least
  0; `hero_spell_cost` (8, no army, the field) by `hero_spend_mana`; `hero_list_slot` (−1, 1, 1);
  `manager_clear_50`; +0x10D plus 1; then `adventure_cast_open`'s `status_window_choose` (1, 1,
  1).
- **Scuttle Boat, in order** (level 2): the target dialog first, run modal and destroyed; +0x38
  0: 732 (to anyone, **no minimap**), free; then `random_between` (1, 100) above the table's
  chance (+0x88 + 0x34: 50, 50, 75, 100): 338 with the name to a human, then charged; else the
  boat of the tile's object word (game +0x4E3BC, 0x28 bytes each) taken off its tile (`hero_hide`
  on the boat), its box Summon Boat's ((dx − 1, dy − 1) to (dx + 3, dy + 2) tiles from the view's
  corner, cut to `view_clip`, §5.8), the sound (`SCUTBOAT.WAV`) played, `screen_save_rect` of the
  box, `view_draw_here` (0) into the back buffer without the boat, `screen_dissolve` (the box,
  −1), the boat's +0x18 cleared, `manager_clear_50`, the sound waited for; then the cost
  (`hero_spend_mana`) and `status_window_choose` (1, 1, 1).
- **The dialogs** (`door_target_create`, `scuttle_target_create`): `dialog_construct` (0, 0, 800,
  600, 1) holding one area (id 0) over the adventure dialog's view item; nothing of their own
  drawn. **Their procedures:** `dialog_proc_base` first; at each message, the clock **strictly**
  past the frame's deadline (`jle` at 0x491926: the adventure loop's idle step takes the deadline
  itself, 0x408A98 `js`) `view_draw_here` (0) and `view_show_step` (0, 0): the view drawn and
  shown, the objects' step. A key down (type 1) of key 1 (Escape): +0x38 0, closed. A mouse move
  (type 4) over the area (`view_area_contains`): when the cell (the screen point / 32, the
  adventure cursor's own, MCL-Q18) differs from +0xEC, +0xF0, it is written there and the tile's
  map item tested: the door's neither +0xC bit 0x100 (blocked) nor 0x1000 (an entrance), the
  scuttle's class (+0x1E) 8 with +0xD bit 0x10 (an empty boat): +0x38 1 and `mouse_set_cursor`
  (0x29, the door's; 0x2A, the scuttle's; type 1, `cradvntr.def`), else +0x38 0 and (0, 1); off
  the area +0x38 0 and (0, 1) at every move. No fog test, no owner test. The left button's
  press (0x200, 0xC) on item 0 (the area) with +0x38 1: closed with it; the right button's press
  (0xE) on item 0: +0x38 0, closed; the door's alone also closes with 0 on 0xD of item 0x7801.
  The lifted caster's own tile is free (`hero_hide` cleared its hero bits; recorded: the door's
  cursor over it): MCL-Q220.
- **The engine** (`h3_adventure`'s door and scuttle, the adventure lane's notes of 2026-11-25)
  refuses and fails in the same order: `SpellReject::NoPoints` 126 and `NoCastsLeft` 339 before
  the dialog; `CastFailed { reason: Target }` the door's 71 (`ADV-QUIRK-55` on: the hero stays,
  the points, the cost and the day's door spent), `Chance` Scuttle Boat's 338; `OutOfWindow`,
  `NotFree`, `NoBoat` and (strict-fixed) `WrongKind` are targets the dialog's cursor refuses,
  which play never sends; the cancel (732) is play's own, nothing reaches the engine. **One
  difference (MCL-Q220, asked):** the lifted caster's own tile takes the door in the original
  (`cast-door-lands`' door cursor over Luna at 600), a click there landing the hero where it
  stands (the points, the cost and the day's door spent), as Town Portal's in its own town
  (MCL-Q218); the engine's `door_free_of` counts the caster as a hero on the tile (`NotFree`).
- **Recorded** (each twice under Wine, the timelines and the `[[cast]]` tables the same, every
  frame of both runs exact against the viewer, no masks; `seq-cast-door`, `seq-cast-door-used`,
  `seq-cast-scuttle`: Luna at (12, 14), the view's corner (3, 6), mana 30): `cast-door-lands`
  (51 lines, 22 screens: the door's cursor over the lake at 400, the arrow over Blue's hero at
  500, the door's over Luna's own tile at 600, the click at 700 on (13, 10) lands her there, the
  view's corner (4, 2), the dissolve to 964, the points 1760 to 1460 and the mana 30 to 5 then),
  `cast-door-cancel` (33, 11: the right button's press at 500, 732, free), `cast-door-water` (32,
  10: the click on the lake at 400, 71, charged at the box's OK at 660), `cast-door-used` (29, 9:
  the day's door written, 339 with the name at the click, free), `cast-door-tired` (29, 9: the
  sequence's `points` 0, 126 at the click, free), `cast-scuttle` (40, 18: the arrow over open
  water at 400, the scuttle's cursor over the empty boat at 500, the click at 600, seed 1: the
  boat's box (448, 192) to (577, 289) dissolved to 864, the mana 30 to 22 then),
  `cast-scuttle-failed` (31, 10: seed 7, 338 with the name at the click at 400, charged at 660),
  `cast-scuttle-cancel` (33, 11: Escape at 500, 732, free). **Seen:** the dialog's first turn in
  the click's millisecond steps the objects (the deadline passed under the book), the next ones
  strictly past each deadline (361, 541: one millisecond after the map's); the cursor's frame
  changes at the move, its point at the next poll (`cast-door-lands`' door cursor at 400 still at
  the parked point, at the move's at 429); after a box (71, 338, 732) the dialog's last cursor
  comes back over the map, as the book's after T5d's boxes (MCL-Q217's case), and after Scuttle
  Boat's dissolve the scuttle cursor stays (no cursor set; a slip, fixed in play at T9: the
  adventure cursor from the dissolve's end on, MCL-Q290 (b)); the door's landing ends as Town
  Portal's (the cursor of the tile under the mouse, `adventure_mouse_again`: the move cursor over
  the lifted hero at 964), its dissolve 264 ms; the scuttled boat's end draws no view of its own:
  the idle redraw due since 720 shows the lake's palette step of 800 at 864. The harness's
  `[[cast]]` `spell` was 0 under a target dialog (its move off the view writes +0x38 0) and
  `Mem.message_box` took the dialog for a box with no text (`told` −2): both fixed in the first
  runs (below). Not recorded: a door from a boat (its 71 on land: the same box and charge), the
  click on the caster's own tile (MCL-Q220), Escape on the door's dialog (the scuttle's path), a
  hidden tile (the original tests no fog).
- **Built** (E24 M6 T5e part A, *provisional*, the agent's choices): the harness: the map
  sequences' `rpress` and `rrelease` (the right button, `xdotool` button 3; the viewer's
  `Action::RightPress` and `RightRelease` after the pointer's move), a situation's hero `doors`
  (+0x10D, `h3mem.DOORS_CAST`, written with the lists' writes), the `[[cast]]` table's `scuttled`
  (the boats in use as the book opened and no longer), the `spell` of a target dialog on top
  (`BOOK_TARGETS`), `Mem.message_box` leaving the target dialogs out (`TARGET_VTABLES`). The
  viewer: `live::Cast::scuttled`, `HeroSpec::doors`; `h3_map_view::casts` `SCUTTLE_BOAT`,
  `DIMENSION_DOOR`, `CastBox`'s `DoorsUsed` (339, the name), `DoorFailed` (71, charged),
  `ScuttleFailed` (338, the name, charged) and `Cancelled` (732), their keys
  `map.cast.doors-used`, `map.cast.door-failed`, `map.cast.scuttle-failed`, `map.cast.cancelled`;
  `refused` maps the door's `NoPoints` (126, Town Portal's `Tired`) and `NoCastsLeft` (339);
  `failed` takes the spell (`Chance` 337 or Scuttle Boat's 338, `NoBoat` 336, the door's `Target`
  71; Scuttle Boat's `Target`, strict-fixed's hidden target revealed empty, nothing); `[map.cast]`
  `dimension_door` (`telptout.wav`), `scuttle_boat` (`scutboat.wav`), `door_cursor` 41 and
  `scuttle_cursor` 42. The timeline: `Loop::cast` opens a `Targeting` for the two spells unless a
  box comes first (the ground's, 126, 339: `cast_told` at the click); `target_step` (the view's
  redraw strictly past the deadline, the first in the click's millisecond); `target_act` and
  `target_moved` (the frame set at the move, the point kept; `target_takes`: the door's tile with
  neither blocked nor an entrance by `Hover::current`, the lifted caster's tile free, and no empty
  boat of `Loop::boats`; the scuttle's an empty boat; off the map nothing); `target_chosen` (71
  and 338 through `cast_told`, charged at the close by `cast_closed`, the door's minimap and
  points first; the landing through `Loop::relocate` with the door's sound, the facts' `to` the
  tile clicked, else `Unplayable::Cast`; the scuttle through `Loop::scuttle`, Summon Boat's box
  dissolved from the screen as it was, `Then::Scuttled`, `Loop::scuttled`: the cost and the
  window, no cursor, the idle redraw); `target_cancelled` (the facts' 732, else refused; the
  door's minimap first). Play unchanged (`MCL-STUB-107`, T5f: `legal_cast_targets` for the
  cursor, `casts::refused` and `failed` for the boxes).

## 6.28 Town Portal's town list from Advanced (M6 T5e part B, read 2026-12-15)

*Done (2026-12-15): read, built, the four sequences recorded twice and exact, the checks passed
(the log's "M6 T5e (part B)"). T5e done; next T5f (play).*

T5e's part B (part A, §6.27). Read whole: `town_gate_dialog_create` 0x5C1AB0 (its drawing, read to
0x5C1D00 before), `town_gate_dialog_row` 0x5C25B0, `town_gate_dialog_run` 0x5C2770 and
`town_gate_dialog_proc` 0x5C2840 again, the bar's callback 0x5C2980 (named
`town_gate_dialog_scrolled`), `hero_relocate_spell` 0x41D360's list and cancel again; the text
item's and the bar's messages (`text_item_message` 0x5BC440, `scrollbar_proc` 0x5964E0) where the
dialog sends them; `town_castle_gate` 0x5D8480's create and texts. `town_gate_dialog_destroy`
0x5C2370 and `_add` 0x5C2400 not read again (inferred).

- **The cast** (mastery 2 or 3, after the refusals of §6.24): the list created with 1 (Town
  Portal's), each game town in game order added when its owner is of the hero owner's team and
  it has no visitor (+0x10 −1: the caster's own town listed, its visitor cleared by the book's
  lift, MCL-Q218), run modal and destroyed; the window manager's +0x38 −1 returns at once
  (0x41D79B: **no box, free**, nothing drawn, the book's cursor left), else the tail of §6.25 with
  the chosen town (its visitor test passes always): `hero_relocate` (hero, entrance, sound, 0, 1,
  0), the points less 300 (200 at Expert), the cost. Every town of the team visited leaves the
  list empty (only Cancel works; not recorded). The engine agrees (`portal_targets`, the
  adventure lane's T5d2b2): the same towns in town order, the caster's own listed.
- **The dialog** (`town_gate_dialog_create`; the Castle Gate's the same with 0): at (247, 65)
  (the screen's middle), 306 × 469 with a shadow (flags 0x12); `TPGate.pcx` whole (id 0) in the
  viewing player's colours (0x200/0xD); the title (0, 15, 306, 30) in `bigfont.fnt` colour 7,
  alignment 1 (id 1: Town Portal's the spell's name, the spell table's +0x4D8; the Castle Gate's
  none, then its static texts of kind 0x18: JKTEXT 40 and 41); a line (14,
  125, 262, 20) in `smalfont.fnt` colour 1 (id 2: GENRLTXT 687; the Castle Gate's JKTEXT 41); nine
  rows (ids 4 to 12) at (14, 155 + 25 k), 262 × 20, `smalfont.fnt` colour 1, alignment 1, no
  text; the selection's frame `TPGateS.pcx` (id 13; 262 × 24 at (14, 151): a two-pixel frame, its
  inside transparent), hidden at once; the picture (id 3): Town Portal's `SpellScr.def` frame 9
  at (111, 44), 83 × 61, the Castle Gate's `hallinfr.def` frame 22 at (78, 40), 150 × 70; the bar
  (id 14) at (277, 120), 16 × 258, not blue (`OvButn2.def`'s 16-pixel frames over
  `sliderV.pcx`), a page of nine, no keys; the OK (`iOkay.def`, Enter) at (15, 402) and the
  Cancel (`iCancel.def`, Escape) at (228, 402), 64 × 30.
- **The run:** the bar reset to the count less eight ticks (`scrollbar_reset`: one below one, so
  up to nine towns never scroll; ten scroll by one), the frame hidden, the nine rows, the dialog
  drawn, the OK disabled (frame 2), modal. **A row** (`town_gate_dialog_row`): past the list's
  end hidden; else its town's name, and a town that takes the hero (Town Portal's every one; the
  Castle Gate's with building 22, both without a visitor) colour 1, the selected one's row with
  the frame moved over it (y 151 + 25 k) and shown; another colour 2 and its state's bit 2
  cleared (no press). **The procedure:** a row's press (its text item's 0x200/0xC: shown, bit 2)
  selects the scroll plus the row, enables the OK (a human's here), hides the frame and draws the
  rows and the dialog again; the OK answers the town's game index, the Cancel −1; nothing else
  (no hint, the right button ignored). **The bar's callback** sets the scroll and draws the rows
  again (the frame shown only while the selected town's row shows).
- **Seen** (the recordings): the list opens in the book's click's millisecond, the book's close
  and the dialog shown at once (247, 65 to 743, 572 with the book's area), the book's cursor kept
  (no cursor set) and moved at the next poll; under it the map stands still (no objects' step: the
  redraw due since it opened runs at its close), the palettes' counters stepping on. Row 0 is
  chosen at once under the hidden selection's frame (`cast-portal-list-own`: the frame, a picture
  with its bit 2, takes no press while hidden). A row's press draws the frame and enables the OK
  in that millisecond; the bar's arrow clicked (press and release in one millisecond) shows the
  rows scrolled and the thumb moved. The OK (or Enter's key up) closes the list and lands in that
  millisecond exactly as §6.25's landing at the click: the dialog's place (with its shadow, to
  561, 542) shown again, the view dissolved from 33 ms on, the cost and the points less 300 at
  the dissolve's end (264 ms), the adventure cursor of the tile under the mouse then. The Cancel
  (Escape's key up) closes it with nothing else than the idle step due since it opened and
  `status_window_choose`: no box, no cost, the book's cursor until a move.
- **Recorded** (each twice under Wine, the timelines and the `[[cast]]` tables the same, every
  frame of both runs exact against the viewer, no masks; Luna at Advanced Earth Magic, mana 30,
  the cost 12): `cast-portal-list` (43 lines, 18 screens: `seq-cast-portal-list`'s three towns,
  the third (entrance (28, 20)) chosen at 400 and OK'd at 500, the view's corner (19, 12), the
  dissolve to 764, the points 1760 to 1460, the mana to 18), `cast-portal-list-cancel` (23, 8:
  the second chosen at 400, Escape at 500 and 560, free), `cast-portal-list-own` (34, 11:
  `seq-cast-portal-list-own`, Luna walked into the first town, its row 0 chosen at 400, Enter at
  500 and 560, the landing on the same entrance to 824), `cast-portal-list-scrolled` (46, 20:
  `seq-cast-portal-list-many`'s ten towns, the bar's bottom arrow at 400 scrolls by one, row 8
  (the tenth) at 500, the OK at 600, the landing on (10, 28) to 864). Not recorded: an empty list
  (every town of the team visited: only the Cancel; nothing new drawn), a town of an ally's
  (listed alike: the team test is the engine's too), the thumb dragged and the track's page (the
  bar's own, `h3_ui::scrollbar`, built and recorded for the scenario list), the Cancel by the
  mouse (the buttons' press as every box's).
- **Built** (E24 M6 T5e part B, *provisional*, the agent's choices): **`h3_ui::town_gate`**
  (common, additive, beside the split and the recruit dialog, which the town screen shares too):
  `GateLayout` (the layout's `[town_gate]`), `Caller` (`TownPortal`, `CastleGate`), `Gate` (the
  title, the line, the towns, each `Town`'s name and `takes`), `layout` (the items in the
  executable's order), `Open` (the run's state: the bar's ticks, the OK disabled, the rows;
  `press`, `moved`, `release`, `key`, `key_up`, `draws`; `Answer::Ok` the town's place in the
  list, `Cancel`). The harness: the `[[cast]]` table's `gate` (`gate_towns`), the list's vtable in
  `BOOK_TARGETS` and left out of `Mem.message_box`. The viewer: `live::Cast::gate`
  (`GateTown`: the entrance and the name), `AdventureLayout::town_gate`, the key
  `map.cast.portal-choose` (GENRLTXT 687; the title the catalogue's `spell.9`), `Start::cast_gates`
  (laid out by the adapter, `Painter::cast_gates`), `Draw::gate` (painted over the map); the
  timeline's `Loop::gate_open` (in the book's click's millisecond when the facts have `gate`),
  `gate_act` (the dialog's inputs, a click's two halves each with a button's press sound; the
  dialog as last drawn held with its cast, `Gating`), `gate_chosen` (the facts' `to` the
  chosen town's entrance, else refused; then `Loop::relocate`), `gate_cancelled` (free, else
  refused; `Loop::cast_closed`'s end). For T5f: `casts::portal_list` (the engine's destinations,
  `portal_targets`' entrances in town order, named by the view's towns); `refused` unchanged (the
  engine's `Occupied` 124 is the nearest town's below Advanced; `NotDestination` none: play sends
  no town the list does not hold). Play itself is T5f's (`MCL-STUB-107`).
- **For the town screen's Castle Gate** (sub-lane `map-client-sub2`, `town_castle_gate` 0x5D8480,
  the Inferno's building 22): the same `h3_ui::town_gate` with `Caller::CastleGate` (the
  `hallinfr.def` frame 22 picture, no spell picture), its `title` and `subtitle` JKTEXT 40 and 41
  (the static texts of kind 0x18, written after the create; keys of its own to add), its towns
  the game screen player's own (player +0x40, its town list's order) but the screen's, each an
  Inferno with building 22 and no visitor, so every row takes (`takes` true; the row's test of
  building 22 and the visitor kept for its rows all the same); the layout's `[town_gate]` (in
  `clients/map/layouts/adventure.toml`, which the town screen reads with the recruit dialog's);
  its Cancel `town_screen_refresh`, its OK the screen's town changed with the visitor relocated
  (`hero_relocate` with 0, 0, 0, 0: no sound) and the screen rebuilt (§3 of the survey,
  `town_castle_gate`'s map entry). A town with no visitor has no Castle Gate travel (GENRLTXT 127,
  `town_castle_gate_click`).


## 6.29 The casts without a target in play (M6 T5f1, 2026-12-15)

T5f cut in two by the user at its start (2026-12-15; four offered: by target, three, the engine's
change first, whole): **T5f1** the casts without a target in play (this section), **T5f2** those
with a target (Dimension Door's and Scuttle Boat's dialogs on the engine's targets, Town Portal's
list from Advanced, MCL-Q220 (a)'s engine change; `MCL-STUB-107` narrowed to them meanwhile).

- **Read again** (`docs/exe/map.toml`'s entries hold it): `adventure_cast_open` 0x41C3B7: the
  window manager's 0x7801 (the book closed by its close, Escape or Enter) jumps to the end, past
  `status_window_choose`: nothing more than the book's own close. `adventure_spell` 0x41C490's
  case 2, **Visions** (0x41C515 on): the spell's sound (`play_sound_file` with the spell table's
  +0x114, `Visions.wav`), +0x129 the mastery, GENRLTXT 66 (`message_box` 0x4F6570 with `edx` 1,
  every picture −1) to a human (`player_id_is_human_here`), **then** the cost
  (`hero_spend_mana` 0x4D92D0 after the box), `wait_for_sample`. Case 4, **Disguise** (0x41C607
  on): its sound (`Disguise.wav`), +0x10E the mastery, the cost by `hero_spend_mana`, the wait:
  **no box** (the inbox note of E12 T28b, "Disguise's likewise", is refuted by the reading and by
  `cast-disguise`: GENRLTXT 66 is Visions' alone). Cases 3 and 5 (View Earth, View Air): `view.wav`
  and `view_world_run` 0x5FBF90, the engine's refusal until E12 T34 (`ADV-STUB-19`).
- **Recorded** (each twice under Wine, the timelines and `[[cast]]` tables the same, every frame
  of both runs exact against the viewer, no masks; on `seq-cast-fly`'s lake, the Elementalist's 30
  spell points): `cast-visions` (`seq-cast-visions`; 29 lines, 9 screens): the book's close at
  300, the box over the map in that millisecond, Return at 500 and 560, the cost (2: 30 to 28)
  spent at the close (`spent` 560), the book's last cursor back after it (MCL-Q217's (a));
  `cast-disguise` (`seq-cast-disguise`; 24, 7): as `cast-fly` (the cost 4 at the click, the
  adventure cursor; the slot's rectangle to 776, the mana bar's digits); `cast-escape`
  (`seq-cast-fly`; 24, 7): Escape's press at 300 closes the book: nothing cast (the table's
  `spell = -1`, `spent = -1`), the screen under the book as it was, the objects' step due since
  the book opened at 300 (the redraw (32, 8) to (743, 572) against the screen before the book:
  the view and the cast button's release), **the adventure cursor** (type 1, frame 0, where the
  mouse manager last drew it: no box saved the book's), as after Fly. The first run's viewer drew
  the book's cursor there (38 pixels, its cursor alone); fixed, and the run compared again with
  `frames --reuse` before the second.
- **Built** (E24 M6 T5f1, *provisional*, the agent's choices):
  - **The viewer:** `live::Cast` reads `spell = -1` as `casts::CLOSED`; `Cast::played` (the
    engine's answer in play: `spent` says only that the cost was spent, the drawing spending it at
    the millisecond it reaches, `Cast::spends_at`; a recording's names it), `Cast::points` (the
    engine's movement points after a landing, taken at `Loop::relocated`'s end in place of
    memory's), `Cast::closed`. `casts::CastBox::Visions` (66, charged at its close, the key
    `map.cast.visions`), `[map.cast]` `visions` and `disguise` (`visions.wav`, `disguise.wav`).
    The timeline: `Loop::book_act` closes the book on a box key's press too when the next cast at
    that millisecond is `CLOSED` (`Loop::book_close`, shared with play), `Loop::book_closed` (the
    adventure cursor, the idle step); Visions' sound at the click before its box
    (`Loop::cast_told`; 66 is Visions' alone, refused for another spell), Disguise through
    `Loop::cast_level` with its sound. `casts::played` turns the engine's answer into the loop's
    cast as a recording's table gives it (`casts::Answered`: the refusal by `casts::refused`, a
    taken cast's `SpellCast` of the hero, its `CastFailed` by `casts::failed`, Visions' 66, the
    boats of `BoatSummoned` and `BoatCreated` (a made one facing right, as the engine's fold),
    `HeroTeleported`'s `to`, the tiles the view after explored that the view before did not, the
    view's spell points and movement points after; none where the original shows nothing the
    answer names: the book's own refusals, a failure no box shows, no `SpellCast` of the hero).
  - **The hosted book's close** (`Loop::add_cast`, `Replay::add_cast`): the host gives the cast
    (its `at` the close's millisecond) and its box laid out, then closes the book;
    `Loop::dialog_gone` keeps the book open through that millisecond's loop turn and then closes
    it as a recording's click does (`book_closing`, `Loop::book_close` after `turn_of_loop`), so
    every later millisecond is the recording's drawing (a test compares play's Fly with
    `cast-fly`'s, `timeline::tests::played`). **Every** close of play's cast-button book gives a
    cast: the engine's, else `Cast::closed` (Escape, Enter, the close, a spell not cast), so that
    no close is the hosted dialogs' whole redraw any more; View Earth's and View Air's give none
    and their notice is the close's box (`Closing::told`).
  - **MCL-Q217 (b):** `Loop::cast_closed` sets the adventure cursor under `Bugs::Fixed` (play's
    default); the comparisons (`h3-map-view sequences --frames`, `Bugs::Original` by default)
    keep the original's book cursor, every recording exact.
  - **Play** (`h3-map-client`): `Session::cast` (`GameCommand::Cast` with no target through
    `HotSeat::play`, so the in-process hot seat and a server's connection alike; the events since
    its `GameAccepted`, `last_events`; a refusal `window::Refusal`: the engine's `CastReject`, or
    the host's words), `book_play::Hosted::chosen` (the spell and the book's mastery of it),
    `crate::cast_play::closed` (the routing: Fly, Water Walk, Summon Boat, Visions, Disguise and
    Town Portal below Advanced cast through the session; View Earth and View Air play's notice
    `notice::Notice::World`, `map.stub.world`, nothing sent, `MCL-STUB-109`: since T6g cast, §6.47; Dimension Door,
    Scuttle Boat and Town Portal from Advanced closed, not cast, `MCL-STUB-107`), the window's
    close (the cast pushed into `start` and the replay, its box laid out with the caster's name,
    `cast_play::hero_name`; a landing's reveal grows the painter, `paint::live_told`, grafted as
    after a walk).
- **Played:** `clients/map/games/book-casts.window.txt` on `map/book/book-casts.toml`'s map with
  `--drawn-cursor` (Luna with 80 spell points, Water Magic at Expert, Scouting at Advanced, six
  adventure spells; Brissa and Ciele knowing Summon Boat alone): Brissa's Summon Boat at None
  with no boat on the map (GENRLTXT 336 at play's seed 0: the draw passed, no boat to bring),
  Ciele's inland (335), Luna's book closed by Escape, Visions (66, the cost at its close), View
  Earth (the notice), Fly, Summon Boat at Expert (a boat made beside her, dissolved in), Town
  Portal below Advanced (the landing on Red's town, the reveal about its entrance). **178 of 178
  frames read back exact, 178 of 178 changes the headless loop's, 218 of 218 made afresh the
  same** (the first run, written line by line with `--keep`: 329 of 329).
- **Left:** T5f2 (the casts with a target in play, `MCL-STUB-107`); the view of the world
  (`MCL-STUB-109`, with E12 T34); a server's window game with a cast (`Session::cast` is the hot
  seat's `play`, the server's connection behind the same seam; not played over the wire here);
  Summon Boat's failed draw (337) and Disguise in play covered by the tests alone
  (`casts::tests::played`, `play::tests`), the window game's seed drawing 336.

## 6.30 The casts with a target in play (M6 T5f2, 2026-12-15)

T5f's second half (§6.29's cut), **taken whole by the user** at its start (four offered: three,
two by spell, the engine first, whole): Dimension Door's and Scuttle Boat's dialogs and Town
Portal's list from Advanced in play on the engine's targets, **asked by a query** (the user's
choice of three: a new `GameQuery`, a `Host` read with the wire stubbed, the book's answer
carrying them), and MCL-Q220 (a)'s engine change.

- **Read:** nothing new of the executable; §6.27's reading of the door's dialog (the lifted
  caster's tile free) and §6.28's list stand. **Recorded** (each twice under Wine, the timelines
  and `[[cast]]` tables the same, every frame exact against the viewer, no masks):
  `cast-door-own` (`seq-cast-door`; 32 lines, 10 screens): the door's cursor over Luna's own tile
  (12, 14) at 400 (its point at 429), the click at 500 lands her where she stands through
  `hero_relocate` (the view dissolved, the corner unchanged (3, 6)), at 764 the points 1760 to
  1460 and the mana 30 to 5, the cursor of the tile under the mouse (frame 2) then; the
  `[[cast]]`'s `to` her own tile. The first run's viewer missed the points' line (a new
  sequence has no recorded points: the timeline copied in, `frames --reuse` exact).
- **The engine** (`cross-lane`, the user's consent; MCL-Q220 (a)): **`ADV-QUIRK-86`**
  (`quirk.adventure.door_onto_own_tile`, `QuirkFlag(92)`, fix-optional: on in `faithful`, off in
  `strict-fixed`), registered by the separate `shared/e24-m6-t5f2-door-quirk` (`h3-content` is a
  shared path; the battle lane's `packs/base/core.toml` and `h3-harvest`'s profile text; the
  faithful core hash 0xd5626d0974be8038 (master's after E09 T92) → 0xb2c741512b0dece8: the 176 adventure replays'
  `ruleset_hash`, `h3-server`'s record test, the bot reports' `engine` line; `docs/06-security.md`'s
  "A cast's targets"), which must merge first. `h3_adventure`: the door's free test leaves the
  caster out under the flag (`door_caster`: its check, its listing `cast_targets`, its effect, an
  arrival from its tile to it, charged as any landing), ADV-SPL-008 amended; and
  `check_cast_ready` (the hero's tests before a target: the door's points and casts of the day,
  Town Portal's points, towns and boat). `h3_game`: `cast_target_refusal` (`check_cast`'s tests
  but the target's own, `check_cast_ready`), GAM-SPL-001 amended. No golden replay (180 and the
  three shipped), bot report or `h3-sim` test moved; the computer's door walk never targets its
  start (`computer/walk/door.rs` picks a node past it). **Protocol v145** (E09 T92a and E12 T31 took v143 and v144):
  `GameQuery::CastTargets { hero, spell }` answered by `GameAnswer::CastTargets { hero, spell,
  targets, refused }`: the targets of `legal_cast_targets` and (*provisional*, the agent's
  addition to the user's choice) the cast's first refusal before its target, so that play shows
  the boxes the original shows before its dialog (126, 339, 748, 685; Town Portal's 126, 125,
  136): the engine refuses a spell with a target sent without one (`MapCastError::Target`) before
  those tests, and an empty list does not say which.
- **Built** (E24 M6 T5f2, *provisional*, the agent's choices):
  - **The book's close waits for the targets** (`crate::book_play`): a place's press on Dimension
    Door, Scuttle Boat or Town Portal from Advanced asks `Session::cast_targets`
    (`GameQuery::CastTargets`, asked without waiting); the book closes on the spell once they
    came, at once in-process; a server's answer later: **the book shown meanwhile, its inputs
    dropped**, the host polling it (`Dialog::waits`) — *provisional* (a server's wait is not
    the original's; a cursor or a hint for it not drawn).
  - **The routing** (`crate::cast_play::closed`): the engine's refusal before the target its box
    (`casts::refused`, free; none: the close with no spell), else the cast given to the loop
    with no fact (`casts::targeting`): the door's or the scuttle's with the engine's targets
    (`Cast::targets`, the dialog's cursor: `Loop::target_takes` reads them in place of the map's
    test, so the own tile is a target under `faithful` alone), its cancel's 732 laid out with
    it; Town Portal's with its list (`casts::portal_list` over `engine::portal_towns`: the
    view's towns by their file's entrances, named as a table names them; the list laid out by
    `Painter::cast_gate`, given with the cast: `Loop::add_cast`'s `gate`).
  - **The choice asked of the host** (`Loop::target_asked`, `TargetAsked`): a click on a tile
    the dialog takes, the list's OK, with the cast unanswered, asks its answer and changes
    nothing; the dialog or the list stays, its closes (another click, the right button, Escape,
    Cancel) dropped until the answer — *provisional* (over a server the dialog waits; in-process
    the answer comes in the click's pass); the host casts at the target (`Session::cast` with
    it, `crate::cast_play::chosen`) and gives the engine's answer in the cast's place
    (`casts::answered`, `Loop::add_target`, `Replay::add_target`: the loop run again from the
    choice, the cast kept in `start` too): the door's landing (`HeroTeleported`, the reveal, the
    engine's points, `Cast::points`), its 71 (charged, its points too), the scuttled boat
    (`BoatScuttled`), 338; a refusal with no box of the original's (the spell points, the host's
    words) closes the dialog free with no fact — *provisional* (the original has no such case).
    The window answers a target asked before a change at or after it is shown, and makes its
    frame anew after the answer. **The cancel** asks nothing: the door's and the scuttle's 732
    (free, the door's minimap first), the list's nothing.
  - `MCL-STUB-107` lifted (its entry and markers removed).
- **Played:** `clients/map/games/book-targets.window.txt` on `map/book/book-targets.toml`'s map
  with `--drawn-cursor` (Luna at (12, 14) with 100 spell points, Air Magic at Basic, Water Magic
  at Expert, Earth Magic at Advanced, the book of Scuttle Boat, Town Portal and Dimension Door;
  a lake with an empty boat on (18, 13); Red's two towns): Scuttle Boat on the boat (sunk, its
  box dissolved), the door's dialog cancelled by the right button (732), the door onto (13, 10)
  (the landing), the door onto her own tile (`ADV-QUIRK-86`: the landing in place), the day's
  third door refused before its dialog (339 with her name), Town Portal's list of the two towns,
  the second chosen and OK'd (the landing on (28, 6)). **222 of 222 frames read back exact, 222 of
  222 changes the headless loop's, 257 of 257 made afresh the same** (the first runs found the
  window showing the click's frame before the answer: fixed above).
- **Left:** a server's window game with a cast with a target (the query and the cast go through
  the `Host` seam, not played over the wire here); the door from a boat and onto a boat's tile
  (the engine's: tested, not recorded); Scuttle Boat's failed draw (338) and the door's 71 in
  play by the tests alone; an empty Town Portal list (every town visited: only Cancel).

## 6.31 A Shipyard's boat dialog (M6 T6a, read 2026-12-16)

T6's first window (the user's cut at T6's start: by window, the four the town shares first; T6a
and T6b taken together, the Shipyard first). Read whole: `shipyard_dialog_create` 0x5D1EF0 (its
drawing read in part at E08 T79a), its procedure `shipyard_dialog_proc` 0x5D25A0 (the vtable
0x643908's +0x24), `shipyard_dialog` 0x5D2720 (the map's run), `visit_shipyard` 0x49E2E0 again,
`town_screen_proc`'s case 6 (0x5D36B4 to 0x5D3858: the town's run), `dialog_def_draw` 0x4EAB40's
flags-0x10 switch on the DEF's type (an adventure DEF, 0x44: `def_draw_group_flagged`).
`shipyard_cursor` 0x40E7D0 and `shipyard_use_case` 0x4085A8 (the click on an own Shipyard, mode
8) stand as E08 T77a2 read them. The engine agrees with every rule here (ADV-SHY-001 to -003,
`OfferKind::Boat`, `ShipyardBlocked`, `OfferRefused`, `BuildBoat`): no question.

- **The visit** (`visit_shipyard`, a human's): `mobilize_hero` (1, 0, 0); a Shipyard not of the
  current player's team flagged first (`set_shipyard_owner`: the hero lifted and put back, radius
  3 revealed, the flag in memory); then by the boat tile (the Shipyard tile's word, bytes 1 and 2,
  0xFF none): none, ADVEVENT 189 with no selected hero, else GENRLTXT 135 with the selected hero's
  name; a boat's or a hero's entrance there GENRLTXT 52 — **its box at (208, 40)**, the message
  box's x and y given (0x49E53E; every other box centred); another class's entrance there the same
  at 64 boats in use (`boats_in_use`), else on (the map never has one: the 64 test is never
  reached on a free tile, so at 64 boats the dialog opens and `create_boat`'s −1 pays nothing,
  silently: the engine has no bound, `ADV-QUIRK-32`); below 1 000 gold or 10 wood GENRLTXT 330;
  else the dialog with faction 0 (`AB02_.def`, whatever the Shipyard). Each box is an OK box with
  no picture. Build (the window manager's +0x38 0x7802): `create_boat` (the tile, the current
  player, not quiet, kind 1, facing 2), then 1 000 gold and 10 wood taken; nothing drawn here (the
  visit's end draws the resource bar, the view's next draw the boat).
- **The dialog** (`shipyard_dialog_create`, its argument the faction): at (235, 106), 329 × 388
  with a shadow (flags 0x12), as the Blacksmith's; `TPShip.pcx` whole (id 0) in the viewing
  player's colours (the others keep their own: the Blacksmith's finding, design-m7 §7.39); the
  title (0, 15, 329, 30) in `bigfont.fnt` colour 7 centred (id 1) and the cost's label (0, 210,
  329, 30) in `medfont.fnt` colour 1 centred (id 2), their texts the static texts of kind 12
  written after the create (JKTEXT 13 "Build A New Ship" and 14 "Resource cost:"); the amounts
  "1000" (84, 285) and "10" (179, 285), 66 × 20, `smalfont.fnt` colour 1 centred (ids 3, 4: the
  executable's own strings); `resource.def` frames 6 (gold) at (101, 245) and 0 (wood) at (196,
  245), 32 × 32, both id −1; `tpshipbk.pcx` (100, 69), 128 × 96 (id 5); the boat (id 6) at (116,
  85), 96 × 64: the faction's DEF (`shipyard_boat_pictures` 0x68A340: Castle `AB02_`, Necropolis
  and Conflux `AB01_`, Fortress `AB03_`, the others none), frame 0 of **group 7**, flags 0x10 on
  an adventure DEF (type 0x44): `def_draw_group_flagged`, its encoding-3 frames drawn with no
  shadow and no flag colour; `StatBar.pcx` (8, 363, 312, 17, id 7) and its text (id 8,
  `smalfont.fnt` colour 1 centred); Build `iBUY30.def` (42, 312) and Cancel `iCancel.def` (224,
  312), 64 × 30, Enter's and Escape's hotkeys, both closing it. **Build disabled** for a current
  player not human (its `enable` with 0) and when the *viewing* player has below 1 000 gold or 10
  wood (0x200/5 with 0x1000, then 0x200/6 with 2: drawn in its frame 2 and taking no mouse); no
  message. The map's visit tests the treasury first, so the map's dialog never shows it disabled:
  only the town's does (and another player's turn's).
- **The procedure:** `dialog_proc_base` first (the buttons' presses, hotkeys and close); a mouse
  move: the item under the mouse (any item taking it, the background and the resource pictures
  too; −1 none) against the window manager's +0x3C, on a change kept there and the status line's
  text Build's GENRLTXT 599 "Build ship", Cancel's 600 "Don't build ship", any other the empty
  text, items 7 and 8 drawn and their rectangle shown; every other message at the frame deadline
  (the map's `frame_deadline`, which the map does not step while the dialog runs) the deadline on
  by the later of **100 ms** (the map's own is 180) and the lateness, the boat's frame on by one
  modulo group 7's count, the dialog drawn whole. **No right button**: nothing answers it.
- **The town's** (`town_screen_proc` case 6, for M7's T6e): the town's Exit set aside (0x200/5
  with 0x4008 to 0x7800) while it runs; 64 boats in use GENRLTXT 52 at (208, 40) as the map's;
  else the dialog with the town's faction, no treasury test first; `resource_bar_redraw` at its
  close; Build: `create_boat` at the town's boat spot for the viewing player, then
  `town_screen_show_build` with 20 (the ship) and the price taken, the bar drawn again. No owner,
  hero or spot test (the engine's `TownCommand::BuildBoat` checks them).
- **Seen** (the recordings): the dialog shows in the step's millisecond (the hero's step at speed
  4 and the visit in one), the cursor kept (none set), the map standing still under it (no
  objects' step), the palettes' counters stepping on; the boat's frames at 180, 280, …: the map's
  deadline due when it opened, then every 100 ms; the status line changes at the mouse's move's
  millisecond (its text alone shown), the cursor at the next poll. Build's click (or Enter's key up)
  closes it in that millisecond: the dialog's place (with its shadow) shown again and the resource
  bar with the price taken (`600 screen 40,106,572,591`), the cursor of the tile under the mouse
  then; the boat drawn at the view's next draw, the boat's last deadline plus 100 (680), the
  objects' step 1 there. Cancel (Escape's key up or a click) the same without the bar. A neutral
  one's flag: the minimap at the close, the view's flag at its next draw (as a mine's, §5.6).
  The boxes open in the step's millisecond as a find's (the box's cursor), centred but 52's.
- **Recorded** (each twice under Wine, the timelines the same, every frame of both runs exact
  against the viewer, no masks; `seq-shipyard` and its four variants: Red's hero Mephala below the
  entrance, Normal's resources written, the map explored but Blue's corner, a pond under Build and
  Cancel so that the cursor after the close is the arrow over water, which no step's cost decides,
  MCL-Q92): `shipyard-build` (38 lines, 15 screens: the pointer over Build at 400, its click at
  600, the bar at 600, the boat at 680), `shipyard-cancel` (34, 14: the pointer over Cancel,
  Escape at 600 and 660), `shipyard-hover` (53, 25: Build 300, Cancel 400, the boat 500 (empty),
  the background 600, gold's picture 700 and off the dialog 800 (nothing shown: already empty),
  Enter at 900 and 960 builds), `shipyard-right` (38, 17: the right button's press and release on
  Build at 400 and 500 and on the boat at 600 and 700 answer nothing, Cancel's click at 800),
  `shipyard-flag` (34, 14: a neutral Shipyard flagged Red's, Escape at 800 and 860), and the
  boxes' (30 lines, 7 screens each, Enter at 800 and 860): `shipyard-poor` (900 gold: 330),
  `shipyard-taken` (a boat on the tile: 52 at (208, 40)), `shipyard-blocked` (no lake: 135 with
  Mephala's name). Two runs before them not kept: both situations explored only the start (the
  step's reveal, which the viewer does not draw in a recording, differed: a ring at the fog's
  edge) and the first's left the pointer over grass at the close (the move cursor, which a step's
  cost decides: MCL-Q92); the kept run's first viewer missed only the new sequences' points line
  (the timelines copied in, `frames --reuse` exact), the second run as recorded and exact.
  **Not recorded:** a disabled Build (the map's visit tests the treasury first: the town's alone,
  M7's T6e), ADVEVENT 189 (no selected hero: the click from the map with none), the click on an
  own Shipyard from the map (mode 8, `BuildBoat`: neither the timeline nor play has it), 64 boats
  in use, a town's dialog (the town screen's harness: M7's T6e).
- **Built** (E24 M6 T6a, *provisional*, the agent's choices): **`h3_ui::shipyard`** (common,
  additive): `ShipyardLayout` (the layout's `[shipyard]`: the assets and the boats by faction,
  `boat`), `Shipyard` (the boat, its group 7's frame count, the price, Build enabled), `Texts`,
  `layout` (the items in the executable's order; the boat an area that takes the mouse, drawn by
  `Open::draws` as `Draw::Placed` group 7 last), `Open` (`press`, `moved`, `release`, `key`,
  `key_up`, `hover`, `step`, `draws`; `Answer::Build`, `Cancel`), `STEP_MS`. **`h3_map_view::
  shipyard`**: the keys `map.shipyard.*` (JKTEXT 13, 14; GENRLTXT 599, 600, 135, 52, 330),
  `Visit` and `visit` (the boat tile from the word, taken, the treasury), `placed` (52's place),
  `boat`, `paid`, `refusal`, `texts`, `dialog`. `asks::Ask::Shipyard` (`Ask::of` for class 87
  from `Seen::boat` and `Seen::taken`: the dialog a question, the boxes no question; its flag
  first; Build's `Reply` the boat (`Reply::boat`) and the price). The timeline: `Question::shipyard`
  (the dialog in place of its box: `Loop::shipyard_open`, `shipyard_step` on the frame deadline,
  `shipyard_act`: the hover, the buttons, Build the question's OK, Cancel its Cancel, the dialog
  gone first), `Answer::boat` (put on its tile at the answer, `Loop::put_boats`, drawn at the
  view's next draw), `Draw::shipyard` (painted over the map, `Painter::view`'s scene). The
  adapter: `Seen`'s boat tile and holder from the live part, the dialog laid out
  (`Painter::shipyard_dialog`: the boat's DEF decoded for its group's count), 52's box moved
  (`box_placed`). The harness: `Mem.message_box` leaves the dialog out (`SHIPYARD_VTABLE`).
- **In play** (`Notice::Shipyard` gone; `MCL-STUB-7` narrowed): the engine's `OfferKind::Boat` on a
  Shipyard's entrance is `Ask::Shipyard`'s dialog (`engine::visits::opened`, at the offer's
  price, its boat tile not known before the answer), asked as the visit's hosted question: Build
  the offer accepted (`wire_answer`'s `Consent::Accept`) and the answer laid from the record
  (`visits::live`: the `BoatBuilt`'s tile, the boat put there in place of the record's told one,
  the price as the gain), Cancel declined, nothing shown; Enter and Escape the dialog's in the
  window (as a box's, not quit). A visit the engine blocks (`ShipyardBlocked`) or refuses
  (`OfferRefused`) its box (`visits::shown`'s Shipyard). **Played:**
  `clients/map/games/shipyard.window.txt` on `seq-shipyard`'s map (`--drawn-cursor`): the dialog,
  Escape (declined), the dialog again with Build's status line, Build (the boat on (4, 6), 19 000
  gold and 10 wood), down and up again (52's box at (208, 40), Enter): **157 of 157 frames read
  back exact, 178 of 178 made afresh the same, 157 of 157 changes the headless loop's** (the
  final build's run; an earlier one 159 of 159).
- **Left:** the click on an own Shipyard from the map (click mode 8, `shipyard_use_case`:
  `AdventureCommand::BuildBoat`; the cursor drawn, the click neither recorded nor played),
  ADVEVENT 189, a record's accepted boat in the record player (no dialog: its boat at the walk's
  end, as before), and the town's dialog and disabled Build (M7's T6e, `QUEUE-ARCHIVE.md`'s inbox).

## 6.32 The University's dialog (M6 T6b, read 2026-12-16)

T6's second window (T6a and T6b taken together, the University second). Read whole:
`university_dialog` 0x5EF500 (its drawing, read in part at E09 T52), its run
`university_dialog_run` 0x5F0A20, `university_slot_state` 0x5F0790, `university_slot_click`
0x5F0AC0, `university_learn` 0x5F0F60 (Buy's callback), `university_cancel` 0x5F0E00,
`university_ok` 0x5F0EF0, the icons' press `university_skill_item_click` 0x5EF490 (their vtable
`university_skill_item_vtable` 0x643BA0), the hint `university_dialog_hint` 0x5F0DC0, the
vtable `university_dialog_vtable` 0x643BD8 whole, the map's call (`visit_object` 0x4AA4DE to
0x4AA5D8) and `dialog_place` 0x5FF240; `university_skills` 0x405E10 and `university_setup`
0x4C06F0 as E08 T55a2 read them (the four in the draw's order, the tile word's index into the
game's universities). The engine agreed with every rule but one order of two refusals' texts
(MCL-Q221, below: changed to the original's).

- **The window** (flags 0x12, a shadow): 465 × 388, built at (135, 206), **the town's place**
  (`town_university_open` 0x5D2DA0 runs it as built); the map's visit places it centred first
  (`dialog_place` with −1, −1: **(167, 106)**), the arrow cursor set and shown (`mouse_set_cursor`
  0, 1). **One window, two pages** of items, each item in the whole list (+0x30) and in its
  page's (+0xD8 the skills', +0xE8 the purchase's); a page hidden by 0x200/6 with 6 (the state's
  bits 2 and 4 cleared: not drawn, taking no mouse and no key) and shown by 0x200/5 with 6. The
  run shows the skills' page (`university_dialog_run`). Ids from 100, in the executable's order:
  - **The skills' page:** 100 `univers1.pcx` (0, 0) whole, **in the viewing player's colours**;
    101 GENRLTXT 603 "University" (21, 16, 422, 20) in `medfont.fnt` colour 7; 102 the flag's
    picture: 0 (the map's) `univbldg.pcx` at (175, 36), 114 × 80, 1 (the Conflux's)
    `hallelem.def` frame 21 at (157, 41), 150 × 70 (the flag picks nothing else); 103 GENRLTXT
    604 (the clerk's words) (27, 129, 410, 70) in `smalfont.fnt` colour 1; for each slot i
    (0 to 3; `university_slot_icons` 0x643B80, `university_slot_bars` 0x643B60) the skill's icon
    `SecSkill.def` 44 × 44 at (54, 234), (158, 234), (261, 234), (365, 234) (ids 104 + 3i), its
    name bar `Univcolr.def` 100 × 18 at (26 + 104i, 212) (105 + 3i) and its level bar 70 below
    (106 + 3i), then the skill's name over the name bar and `skill_level_names`' first ("Basic",
    whatever the state) over the level bar, `smalfont.fnt` colour 1, both id −1;
    `box64x30.pcx` (199, 312), 66 × 32 (id −1); **116 OK** `iOkay.def` (200, 313), 64 × 30,
    **Escape and Enter**. Every text centred (alignment 1).
  - **The purchase's page:** 117 `univers2.pcx` (0, 0) whole, its own colours; 118 the skill's
    name (179, 27, 100, 16); 119 its icon (210, 50), 44 × 44; 120 "Basic" (179, 97, 100, 16); 121
    the tuition (28, 133, 409, 67); 122 `resource.def` frame 6 (gold) (216, 208), 32 × 32; 123
    "2000" (the executable's `%d` of 2 000) (196, 259, 69, 17); `box64x32.pcx` (147, 299), 66 ×
    34 (−1); **124 Buy** `iBuy30.def` (148, 300), 64 × 32, **no hotkey**; `box64x32.pcx` (251,
    299) (−1); **125 Cancel** `iCancel.def` (252, 300), 64 × 32, **Escape**; all
    `smalfont.fnt` colour 1.
  - **126 the status line** (8, 362, 448, 18), `smalfont.fnt` colour 1, empty; in neither page
    (always shown, the newest item).
- **A slot's state** (`university_slot_state`, at the run, after a purchase and after Cancel):
  the icon's frame (skill + 1) × 3 (the skill at Basic) and its **hint** (the status line's
  text, no right text); the bars' frame **0 known** (GENRLTXT 605 "already knows"), **2** for
  the hero's class's weight 0 (606 "cannot learn") or **eight skills** (607 "cannot learn any
  more", `+0x101 == 8`), else **1 learnable** with 608 "%s %s will cost %d gold" (Basic, the name,
  2 000), **in that order**. The gold is not tested: a learnable slot looks the same without it.
- **The hover** (no procedure of its own: `transformer_dialog_proc` 0x5666F0's base, and the
  default `dialog_mouse_move` does nothing, the vtable's +0x34 giving no status item): the items'
  own (`dialog_item_message` type 4) name the newest item whose box holds the point and whose
  state has the flag 2 (a hidden page's take none; a text, a picture, a bar and the status line
  itself take it), a button disabled with 0x20 (Buy without the gold) **passing it on to the
  items under it** (`def_button_message` 0x45669C); only on entering another item
  (`hovered_item` 0x6AAC68) `university_dialog_hint`: its hint (the icons' state texts, OK's
  Help.txt 632 "Leave the university", Buy's GENRLTXT 610 "Purchase %s" with the name, Cancel's
  Help.txt 631 "Cancel", the gold's GENRLTXT 626 "Gold", else none: empty) into the status line
  and **the dialog redrawn whole and shown**. **Off every item nothing** (the line keeps its text).
- **A left press on an icon** (`university_skill_item_click` with (1, 0) **at the press**,
  `dialog_def_message` 0x4EA8CE; the bars and the names take none): the purchase's own icon
  nothing; a slot's `university_slot_click`: known, the class's 0, eight skills (the same order)
  its text in **a box of style 1** (an OK, no picture, centred), the dialog under it as it was;
  learnable: the skills' page hidden, the purchase's shown, the chosen skill (+0xD4), the tuition
  GENRLTXT 609 (Basic, the name, 2 000, a quoted line) and the name written, its icon's state,
  **Buy disabled** (its `enable` with 0: state 0x20, frame 2) unless **the hero's owner** holds
  2 000 gold, Buy's hint 610 with the name, the dialog redrawn whole; **the status line kept**.
- **Buy** (`university_learn`, its click: the release over it): 2 000 gold from the hero's owner
  (no test: the enabling is it), `hero_learn_secondary_skill` (skill, 1), the purchase's page
  hidden and the skills' shown, the four slots' states again, the dialog redrawn whole; the
  resource bar not drawn (the visit's end draws it). **Cancel** (its click or Escape) the same
  without the purchase. **OK** (its click, Escape or Enter on the skills' page) ends the dialog;
  the map's visit then sets the team's kind mark (no tile mark), the town's draws the resource
  bar again. A key reaches only a shown button: **Enter on the purchase's page does nothing**.
- **The right button:** an icon (either page) a **popup** (style 4, held while the button is,
  no picture) of the skill's **Basic description** (the skill texts' +4); OK's Help.txt 632's
  right text "Leave the university", Cancel's 631's "Return to skill selection" (the buttons'
  callbacks, 0xE); Buy's (disabled too: a button's right press tests no disabled bit) 633's
  right text "Learn %s %s for %d gold." (Basic, the name, 2 000) **with the skill's picture**
  (type 20, subtype skill × 3 + 3: `secsk82.def`, the caption "Basic" and the name); the gold's
  `dialog_right_click` its right text GENRLTXT 243 (the resources' description); any other item
  nothing.
- **Not the engine's order** (**MCL-Q221**): `h3_heroes::university_slot` tested the hero's room
  (eight skills) before the class's weight, the original the weight first: a hero of eight skills
  whose class weighs a slot's skill 0 is told 606 by the original and was `NoRoom` (607) in the
  engine. Nothing else differs (both refuse it; the slot looks the same); the client shows the
  engine's state's text. **Answered (a) by the user** (2026-12-16): the engine's order changed to
  the original's in this task (`cross-lane`, `h3-heroes`: the class's weight, then the room;
  HER-CHG-004 amended), so the client's text is now the original's.
- **The town's** (for M7's T6e): `town_university_open` builds it with the flag 1 (the Conflux's
  picture) and Fire, Air, Water and Earth Magic, and runs it **at (135, 206)**, not centred; the
  resource bar drawn again at its close (the town screen's).
- **Seen** (the recordings): the dialog as it opens with no item entered (the status line empty)
  and the arrow cursor; the hover as read (a bar's text and the background empty, the line kept
  off every item); **a button's or an icon's press and release are moves too**: after an
  icon's press the purchase's page shows with the line emptied by the item now under the mouse
  (its background), after Cancel's, Buy's and a box's OK the skills' page's item there (recorded:
  `purchase`, `cancel`, `learn`, `refused-closed`; ours re-hovers the point after each press and
  release, and after the engine's answer to Buy); a disabled Buy (no gold) is drawn in its frame
  2 and passes the hover on to its box; the right press's popups centred, Buy's with the skill's
  picture and "Basic" and the name under it.
- **Recorded** (`h3map.py university`, the runbook's "The University"; `clients/map/university/`,
  each twice, every box exact, 0 pixels differing): the engine's four skills of the map
  (Resistance, Eagle Eye, Ballistics, Artillery) written into the original's University; a
  Wizard with Eagle Eye (Resistance refused by the class, Eagle Eye known, the others
  learnable), a Knight of eight skills (all four 607), the Wizard with no gold (Impossible's
  start, the engine's too). Thirty recordings: `open`; the hovers `hover-barred`, `-known`,
  `-open`, `-ok`, `-bar`; the refused slots' boxes `refused-barred`, `-known`, `-full` and
  `refused-closed` (the box's OK); the purchase's page `purchase` and its hovers
  `purchase-buy`, `-gold`, `-cancel`, `-chosen`, `purchase-enter` (Enter nothing); `cancel`,
  `cancel-escape`; `learn`, `learn-two` (both learnable skills in one visit); `learn-closed`
  and `leave-escape` (closed: the hero's skills and the treasury after, 2 000 gold paid); `poor`
  and `poor-buy` (Buy disabled, its hover passed on); the right presses `right-icon`, `-ok`,
  `-buy` (with the picture), `-poor-buy`, `-cancel`, `-gold`. A first run found the status line
  after a click (ours kept the hover's text: the press and release as moves, above) and the
  poor situation's engine at Normal's 20 000 gold (its `resources` were no difficulty's start):
  both fixed before the two kept runs.
- **Not recorded:** the town's (`town_university_open`: the town screen's harness, M7's T6e), a
  hero of eight skills at a slot its class weighs 0 (MCL-Q221's case: the engine's order now the
  original's, the unit test pins it), a
  press and a release apart over two items, Enter and Escape with the mouse holding a button, the
  turn's time expiring with the dialog open (`dialog_close_on_time_expired`).
- **Built** (E24 M6 T6b, *provisional*, the agent's choices): **`h3_ui::university`** (common,
  additive): `UniversityLayout` (the layout's `[university]`, with `secsk82.def` for Buy's
  popup), `Slot`, `Skill` (its texts the host's, formatted), `University` (the skills, the
  price, the payer's gold, the town's flag), `Texts`, `layout` (both pages' items in the
  executable's order; the executable's −1 items ours distinct, `NAMES`, `BOXES`), `Open` (`hover`
  by the newest shown item a disabled button passing it on, `press` an icon's at the press, a
  button's on the input of `h3_ui::input` over the shown page alone, `release`, `right_press`,
  `right_release`, `key` (Escape OK's or Cancel's by the page, Enter OK's on the skills' page),
  `key_up`, `let_go`, `learnt` the slots and the gold again, `forget_hover`; `Answer::Refused`,
  `Popup`, `Learn`, `Leave`), `PLACE`, `TOWN_PLACE`. **`h3_map_view::university`**: the keys
  `map.university.*` (GENRLTXT 603 to 610, 626, 243; Help.txt 631 to 633), `university` (the
  view's decision), `slot`, `price`, `gold`, `of` (the engine's skills by their handles, the
  original's numbers, their names and Basic descriptions through the catalogue), `open` (the
  map's centred, a town's at its place with the Conflux's building), `Kit`, `child` (a refused
  slot's OK box, a popup with Buy's picture), `Open` (its child, the engine's commands,
  `after`, the press's and release's move). `h3-map-view university` (the harness's ours).
- **In play** (`MCL-STUB-7` narrowed): the engine's `Decision::University` on the map is hosted
  over the map in place of its notice (`crate::university_play`, `HostedWindow::University`,
  `paint::hosts_window`): Buy the session's `UniversityAnswer::Buy` (the dialog given the view
  after it: the slots and the treasury), OK its `Leave` (the decision closed, no closing answer
  after it), a refused slot's box, the popups held by the right button; `Notice::University`
  stays the fallback.
- **The side check** (lesson 4 of T6a): play routed Enter and Escape to a dialog over the map
  only for a message box and the Shipyard's dialog (`drawn.message`, `drawn.shipyard`): over
  Town Portal's town list and a cast's target dialog (Dimension Door's, Scuttle Boat's) Escape
  was the window's quit. Fixed: `Loop::box_keys` (the list or a target dialog open, as far as
  the loop ran; `Replay::box_keys`) joins the window's check (tests: `gates`, `targets`,
  `played_targets`).
- **Left:** the town's dialog on the town screen (M7's T6e, `QUEUE-ARCHIVE.md`'s inbox), MCL-Q221's
  case recorded, the turn's time's close.

## 6.33 The tavern's rumour (M6 T6c1a, read 2026-12-17)

T6c1's first part (MCL-Q222: the rumour modelled in the engine before the tavern dialog is drawn).
Read whole: `rumour_pick_map` 0x4CCFB0 and `rumour_pick_special` 0x4CD170 (both unnamed until
now), with `rumour_pick_text` 0x4CCF20 and `rumours_load` 0x4B8410 as read for E24 M1 T4a; the
two draws' sites (`new_game_rumour_roll` 0x4C0451, `week_rumour_roll` 0x4C8D48), the map read's
rumours (`new_game_bans` 0x4C29B9 to 0x4C2AAE), the reset (`game_state_setup` 0x4CDF20: the text at 0x4CE3EB, the
flags at 0x4CE477; the date 1/1/1 by `game_reset` 0x4BF225) and the dialog's use (0x5D7F7F).
Sources: the code reading; VCMI (develop, `NewTurnProcessor::pickNewRumor` and its four pickers)
agrees on the draw's shape and differs on two bugs (MCL-Q223); the wiki's Tavern page says only
that rumours may tell the Grail's terrain and its level.

- **One rumour for the game** (game +0x4E419, 300 bytes of text), every player's: drawn at the
  new game (after `refresh_guard_flags`, before the Artifact Merchants' stock) and at **every
  week's start** (`new_day_week_events`, unconditional, after the heroes' Stables bits and before
  the neutral towns' garrisons). Nothing else redraws it. The tavern dialog shows it to a human
  in GENRLTXT 217's frame ("After a generous tip…", `%s` the rumour); a computer never reads it.
- **The roll:** `random_between(1, 100)` (the game's one generator): 1–32 a text rumour, 33–65 a
  map's rumour, 66–100 a special one.
- **A text rumour** (`rumour_pick_text`): 256 used flags (game +0x4E546, all clear at the new
  game; all cleared when none is left), n = `random_between(1, unused)`, the n-th unused marked,
  **row n shown** (row 0 never, rows repeat; 256 unused and n = 256 reads past the table and
  crashes). `randtvrn.txt` has exactly 256 rows. **Fixed in both rulesets** (MCL-Q222, the
  user's ruling): the marked flag's row is shown, no quirk flag; the crash with it.
- **A map's rumour** (`rumour_pick_map`): a map without rumours takes a text rumour; else the
  same pick over the map's rumours with their own used flags (the entry's +0x10, clear at the map
  read), **without the skew** (the n-th unused is the one shown); its text (the map's, the name
  never shown; empty possible). The copy is unbounded: a text of 300 bytes or more runs over the
  text flags and the vector (state corruption: never copied in the engine).
- **A special rumour** (`rumour_pick_special`), in order:
  1. `random_between(1, 100)` below 80 **and** the day number above 1 (never at the new game):
     up to 200 tries of `r = random_between(6, 9)`, the Thieves' Guild row r ranked over the
     colours (`thieves_guild_row_value`, `thieves_guild_rank_sort`; a defeated colour −1); the
     first try whose sorted row's first two values differ tells its first colour (clamped to 0–7)
     with **GENRLTXT 209 + (r − 6)** (209 "%s has found the most obelisks.", 210 "… the most
     artifacts.", 211 "… the most powerful forces.", 212 "… earns the most gold."), the name
     `player_display_name`'s (the player's name, or the colour's for a default "Player" or
     "Computer", first letter upper-cased). **Each text ranks the row after its statistic's**
     (obelisks are row 5, artifacts 6, army 7, income 8): 209 names the artifacts' leader, 210
     the army's, 211 the income's, and 212 a row 9 that `thieves_guild_row_value` never writes
     (its nine cases end at 8), so the stack's stale values are ranked (MCL-Q223).
  2. Otherwise (the roll 80 or more, day 1, or 200 ties) with a Grail buried (+0x1F696, cleared by
     the dig) `random_between(1, 100)`: **1–50 its direction**, GENRLTXT 264 ("…in the %s regions
     of the world.") on the surface or 265 ("…of the underworld.") below, with ArrayTxt's
     directions (records 148–156: northern, northeastern, eastern, southeastern, southern,
     southwestern, western, northwestern, central); **51–100 its terrain**, GENRLTXT 213 ("The
     ultimate artifact may be found %s.") with the Grail tile's terrain's text (ArrayTxt 158–167
     by terrain id, `rumour_terrain_texts` 0x6A5D24). The direction reads **only the column**:
     x < 0.33 s northwestern (7), x > 0.66 s southeastern (3), else central (8), s the map's size
     in f64 (exact in integers: 100 x < 33 s, 100 x > 66 s for every size, no product of an
     original size being whole); the compiled row tests repeat the column's, so the branches to
     southwestern, western and eastern are dead and the row is never read (MCL-Q223).
  3. Without a Grail a text rumour.
- **The game's one generator draws** at each step above (the roll, the pick, each leader try, the
  Grail's roll), so the rumour's draws sit between the week's other draws in the original's order.

**The rulings** (the user, 2026-12-17): MCL-Q222, the text pick's skew and its crash fixed in
both rulesets (the marked flag's row is told; no quirk flag); MCL-Q223 (1) each leader's text
names its own statistic's leader, (2) the region from the column and the row, both fixed in both
rulesets, no quirk flag; (3) the Grail's terrain told as the original, E09 decision 284 ("the
direction alone, never the tile") amended: a rumour tells the region of the map's thirds and the
level, or the tile's terrain, never a column, a row or a tile.

**The model as built** (GAM-RUM-001 to -005; `crates/h3-game/src/rumour.rs`):

- **Data** (ADR-0006): the adventure part's `[params.rumours]` (`h3_adventure::RumourParams`,
  adventure ruleset part v37): `texts` 256, `odds` [32, 33, 35], `leader` 79, `leader_tries` 200,
  `direction` 50, `regions` [33, 66]; none, no rumour (the test packs). The map's rumours by count,
  `GameSetup::rumours` (map import v41; the client reads the texts from the map file).
- **State:** `Rumours` (the rumours' stream, the rumour, a used flag per text row and per map
  rumour) in **the hero pool's block** (`HeroPool::rumours`, an `Option<Arc>`): no fork cost (the
  adventure TRAPS' field on `GameState`), written once a week, a pool copy one reference count.
  Hashed at the pool's end (game state hash v51). A world (E31) has none (its stream is the
  server's; no rule reads the rumour).
- **The stream:** `StreamId::RUMOURS` (9, a `shared/` change, ADR-0017 point 4): no other draw
  moves (the test `the_rumours_stream_moves_no_other_draw`), so the goldens' outcomes keep.
- **When:** at the build after the start's tavern fill (`rumour::at_start`; day 1, so no leader)
  and on every week's first day after the adventure's week step, before the neutral towns'
  garrisons (`rumour::weekly`), the original's place in `new_day_week_events`.
- **The draw:** the roll of 1 to the odds' sum; a text (`pick` over the text flags: when none is
  unused all are cleared, n of 1 to the unused count, the n-th unused marked and told), a map's
  (the same over the map's flags; none: a text), or a special one: a roll of 1 to 100 up to
  `leader` and day above 1 tries up to `leader_tries` statistics drawn with equal chances, each
  statistic's single leader read once (`leader`: the undefeated players' Thieves' Guild value of
  its own row, `town::thieves::value`, a tie none); else with the Grail buried
  (`AdventureState::grail_buried`) a roll of 1 to 100 up to `direction` tells `GrailRegion`
  (`region`: 100 x < 33 width west, 100 x > 66 width east, rows by the height alike; exact on the
  original's sizes, whose products are never whole), above it `GrailTerrain` (the tile's terrain);
  else a text rumour.
- **The kinds** (`h3_game::Rumour`, never text): `Text { row }`, `Map { index }`,
  `Leader { statistic, player }` (`LeaderStatistic` in GENRLTXT 209 to 212's order),
  `GrailRegion { region, underground }` (`Region` in ArrayTxt 148 to 156's order),
  `GrailTerrain { terrain }`.
- **The view:** a query, as the Thieves' Guild (`h3_game::rumour`; protocol v149's
  `GameQuery::Rumour` answered by `GameAnswer::Rumour`): the rumour to a **human** player whose
  tavern may open (its turn, a town with a standing Tavern or a map Tavern's decision:
  `town::thieves::guild_level`, the guild's gate), none otherwise. Not in the observation (the
  gate follows the turn, the towns and the decisions, which no event tells the fold), never told
  by an event; the state the same whatever is asked. A computer player gets none (the original's
  dialog shows it to a human, 0x5D7F7F; ADR-0023 point 7: the rules read `human` as the game has
  it); the env's observation has none (no encoding moves: AI-Q3's batches are human seats, but
  the env asks no query).
- **What a client shows** (T6c1b): GENRLTXT 217's frame round the text: `Text` `randtvrn.txt`'s
  row; `Map` the map's rumour `index`'s text (h3m's rumour list, its name never); `Leader`
  GENRLTXT 209 + statistic with the player's display name (`player_display_name`: its name, a
  default Player or Computer the colour's from `PlColors.txt`, first letter upper-cased);
  `GrailRegion` GENRLTXT 264 (surface) or 265 (underground) with ArrayTxt 148 + region;
  `GrailTerrain` GENRLTXT 213 with ArrayTxt 158 + the terrain's original id (the handle's).
- `TWN-STUB-25` lifted; no stub added.

## 6.34 The tavern dialog (M6 T6c1b, read 2026-12-17)

T6c1's second part (MCL-Q222: the dialog on the engine's rumour of part A, §6.33). Read whole:
`tavern_dialog` 0x5D7EC0, its constructor `tavern_dialog_create` 0x5D70B0, its procedure
`tavern_dialog_proc` 0x5D7B30, `tavern_dialog_hint` 0x5D7920 again, its vtable 0x643980 (+0
`tavern_dialog_delete` 0x5D7880, +4 `tavern_dialog_show` 0x5D7E20, +8 `tavern_dialog_hide`
0x5D7E70), the clip table's 6th entry (`Tavern`, no loop), `dialog_redraw` 0x5FF020 and
`video_redraw_any` 0x597740 for the clip's redraws; `map_tavern_visit` 0x5D7E90 and
`town_tavern_click` 0x5D82B0 as E09 T32 read them. Measured under Wine where the reading leaves
it open (the clip's clock, its pause; the hover off the dialog). No engine change: the view's
`tavern` (TWN-TAV-002, protocol v70) and part A's `GameQuery::Rumour` give every fact the dialog
shows.

- **The window** (both callers', not centred): at (202, 48), 395 × 504 with a shadow (flags 0x12);
  items in the executable's order (their draw's): `TPTavern.pcx` whole (id 0) in the viewing
  player's colours (0x200/0xD with `game_screen_player`), `TPTavDes.pcx` (29, 372, 234, 36, id 10),
  `TPTavRol.pcx` (7, 478, 381, 19, id 13), `TPTavSel.pcx` (70, 297) and (160, 297), 62 × 68 (ids 8,
  9: the selection frames, drawn under the portraits); the texts JKTEXT's "Tavern" (id 1: 0, 20,
  395, 30) and "Heroes for Hire" (id 3: 29, 271, 233, 30) in `bigfont.fnt` colour 7 (the static
  texts of kind 22), the rumour (id 2: 35, 188, 326, 80), the price (id 4: 273, 320, 94, 20:
  `hero_price` by `%d`), the description (id 7: 29, 372, 234, 40) and the status line (id 14: 7,
  478, 381, 20) in `smalfont.fnt` colour 1, all centred; the portraits (ids 5, 6: (72, 299) and
  (162, 299), 58 × 64, each the hero table's large portrait +0x34); the price's area (id 15: 272,
  285, 96, 54); Recruit `TPTav01.def` (id 12: 272, 355, 96, 54, Enter), the Thieves' Guild
  `TPTav02.def` (id 11: 22, 428, 64, 30, T) and Cancel `iCancel.def` (id 0x7800: 310, 428, 64, 30,
  Escape, closing).
- **The facts:** the rumour framed by GENRLTXT 217 for a human (part A's kinds, §6.33's "What a
  client shows"); the first present offer selected (0x6AA628) with its frame shown and the
  other's hidden, its description GENRLTXT 216 (name, level, class, its worn artifacts but the
  spell book and the war machines plus its carried ones: `hero_worn_count`,
  `hero_backpack_count`; for exactly one the text's last two characters made ".", the
  executable's own cut of "artifacts."); a missing offer's frame hidden and no portrait; **after
  a missing first, the second's portrait not given either** (0x5D80D0: the message's subtype is
  still the price's text; MCL-Q225). Recruit disabled (0x200/5 with 0x1000: its frame 2) for gold
  below the price, no offer selected, 8 heroes on the map or, in a town's tavern
  (`tavern_from_map` clear), a visitor in the town, fixed at the opening; hidden for a computer.
- **The hover** (0x5D7DC6: the items' dispatch, then the hint when the item pair differs from the
  dialog's +0x64/+0x68): the newest item holding the point names it (the hidden frames and the
  disabled Recruit too); off the dialog the hint of none (empty: measured). `tavern_dialog_hint`
  writes the text and redraws items 13 and 14 **without the screen**: the screen's line is the
  one the last whole redraw showed (MCL-Q224). The hints: an offer's "Select %s" (TvrnInfo 4; none
  for a missing one), the guild's (5), the price's (6), Cancel's (7), Recruit's for a human its
  refusal (0 gold, 1 with 8 at exactly eight heroes, 2 a town's visitor) or "Recruit %s the %s"
  (3) of the offer in the dialog's **slot +0x60** (0 at the opening whatever is selected, the last
  portrait pressed), none for a missing one; every other item none.
- **The presses** (`tavern_dialog_proc`): a portrait pressed by either button (0x200/0xC or 0xE,
  at the press): the slot taken; a present offer selected (frames, description); the right button
  then holds the offer's **view-only hero screen** (`hero_screen_show` with no dismissal and its
  held flag, `hero_screen_view_only` set by the dialog: the kingdom's list and its frame hidden,
  the crest of no player's, Dismiss off), the clips paused around it; then (every such press) the
  clip started again when none runs and the dialog redrawn whole and shown. Recruit's click (or
  Enter) the window manager's +0x38 12 (the hire, `map_tavern_hire` or `town_tavern_hire`, the
  caller's), Cancel's (or Escape) 0x7800; the guild's (or T) `thieves_guild_new` with −1 over the
  dialog, the clips paused (E24 M7 T6b1). No double click; no right-click text on any item.
- **The clip** (`tavern_dialog_show`: `video_play_in_dialog` with the 6th entry at the screen's
  (272, 104), 256 × 120, 75 frames at 15 a second, playing on; then `dialog_show`, one decode at
  the show): **frame 0 from the opening, frame k from ⌊1000 (k + 1) / 15⌋ ms** (133, 200, 266,
  …, 74 at 5000, 0 again at 5066), circling; paused at a right press (the frame kept), and
  at the release **its next frame at once, the rest a period apart from there** (measured: the
  probe's and `popup`). A whole redraw while the clip shows its first frame decodes it once more
  (`video_redraw`'s test): not modelled, as the result window's (`h3_view::clip`).
- **Sounds:** none of the dialog's own (`scripts/exe.py sounds`: no site in `tavern_dialog`, its
  procedure, hint, show or hide, nor in `visit_object`'s case 95, `map_tavern_visit` or
  `map_tavern_hire`); its three buttons' press `button.wav` through `h3_ui::press`
  (`button_press` 0x4568B8's row, built: `h3_ui::tavern::Open::sounds`); the town's hire's
  `buildtwn.82M` (`town_tavern_click` 0x5D83D1) M7's, its row's stub unchanged. The ledger's
  check passes.
- **Seen** (the recordings): the dialog shows in the step's millisecond (hero speed 4), as read;
  the hover changes the dialog's status line (read from memory) and nothing on the screen until a
  portrait's press or a held screen's end redraws it whole; off the dialog the line's text is
  emptied (the item pair changed: none's hint); a right press on Recruit, the price or Cancel and
  its release nothing; a held hero screen covers the dialog whole (its own box compared), the
  clip paused under it; the original's cursor may stay drawn where the pointer was while the
  clock stands (masked at every point visited).
- **Recorded** (`h3map.py tavern`, the runbook's "The tavern"; `clients/map/tavern/`, three
  situations, Red's Knight below a Tavern anchored at (11, 9): Normal's gold, Impossible's none,
  eight heroes on the map; the engine's two offers written into the original's tavern and their
  records; the original's own text rumour given to ours): thirteen recordings, 51 shots, each
  twice (the second with `--record`), every shot exact (0 pixels differing inside its boxes, the
  status line the same, the closings the same): `open` (0 to 1000: the clip's frames 1 to 3 at their
  first milliseconds and the one before, 14 at 1000), `hints` (Recruit's, the second offer's Select, the guild's, the
  price's, Cancel's, none on the title and off the dialog; the screen's line empty), `select` (the
  second offer pressed: its frame, description and Select on the screen; Recruit's hint its; the
  first again), `popup` (the second offer's right press at 230: its view-only screen held to 700,
  then the clip's next frame at once), `right-other` (Recruit, the price, Cancel: nothing),
  `cancel`, `escape`, `enter` (closed: Cancel, Cancel, Recruit 0), `poor` (Recruit in its frame 2,
  its refusal's hint, Enter and its click nothing), `full` (eight heroes' hint), `missing-first`
  (neither portrait, MCL-Q225; Recruit's hint none; a press on the missing one), `missing-second`,
  `wrap` (frame 74 at 5000, 0 at 5066). The first runs not kept: the dialog read on top a
  millisecond after the clip began in most (the game held at the step's millisecond: the clip
  then a millisecond early against the shots; since, the opening is set by the clip's first
  change, 133 ms after it), the cursor left drawn at an earlier point (masked since), a right
  release redrawing with no held screen (ours fixed). **Not recorded:** the town's Tavern (its
  opening the town screen's; sub2's M7), a rumour of another kind, the guild's button (play's), a
  double click (no handler), a computer's dialog.
- **Built** (E24 M6 T6c1b, *provisional*, the agent's choices): **`h3_ui::tavern`** (common,
  additive): `TavernLayout` (the layout's `[tavern]`, the clip's name with it), `Offer`, `Refusal`,
  `Tavern`, `Texts`, `Clip` (frames and rate), `layout` (the items in the executable's order; the
  second portrait's slip in `Bugs::Original`), `Open` (`hover` by the newest item holding the point,
  hidden ones too, off every item none; the screen's line `on_screen` kept apart from the dialog's
  `status` but in `Bugs::Fixed`; `press` a portrait's at the press, a button's through
  `h3_ui::input`; `right_press` a present offer's `Answer::Held`, `right_release` its whole
  redraw; `key` by the original's scan codes (`HOTKEYS`); `frame`, `pause`, `resume` the clip's
  clock; `clip_picture`; `sounds` the press samples; `draws` with the clip's frame last as a
  24-bit picture at (272, 104); `Answer::Recruit`, `Thieves`, `Cancel`), `PLACE`, `CLIP_AT`.
  **`h3_map_view::tavern`**: the keys `map.tavern.*` (JKTEXT 37, 38; GENRLTXT 216, 217, 209 to
  213, 264, 265; TvrnInfo 0 to 7) and the families `tavern-rumour` (RandTvrn), `rumour-region`
  (ArrayTxt 148), `rumour-terrain` (ArrayTxt 158); `price`, `refusal` (the gold, the rules' most
  heroes, the town's `visitor`), `description` (the one-artifact cut), `offer` (the view's
  `tavern`: the look's name and portrait, the class, the counted artifacts), `rumour` (the five
  kinds; the terrain's handle by its key), `framed`, `texts`, `of`, `open`, and `facts` (a tavern
  hero's primary skills, own morale and luck and most spell points derived from its view by the
  engine's `h3_heroes` and `h3_game::facts` functions, no bonuses: *provisional*, the view gives
  a tavern hero no facts). **`h3_map_view::hero::tavern`** and `Screen::view_only` (the held
  view-only screen: no list nor its frame, the crest `NO_OWNER` 8, Dismiss off, the hero's own
  formation and tactics). **`h3-map-view tavern`** (`h3_map_client::tavern`: the situation begun by
  the engine, the hero stepped on, the engine's offers and rumour printed, `--rumour` and
  `--missing`, timed inputs and shots, the clip read from `Data/Video.vid` or the repository's
  `original-data/tavern-videos.vid`). The harness's `h3map.py tavern`. `TVRNINFO` joins the battle
  client's test of the catalogue's tables (`h3-battle-client/src/text.rs`).
- **Left:** play (T6c2: the map Tavern's `Decision::Tavern` hosted in place of its notice,
  `MCL-STUB-7` kept; Recruit the engine's `TavernAnswer::Hire`, Cancel its `Close`; the guild's
  button at level 0; the profile per MCL-Q224 and MCL-Q225); the town's Tavern (M7, sub2's inbox);
  a rumour of another kind than a text's recorded (the situations' maps have none of their own;
  a leader's needs a later week: unit-tested only); the whole redraw at the clip's first frame;
  the guild's button pressed (its window is play's, T6c2).

## 6.35 The map Tavern's dialog in play (M6 T6c2a, 2026-12-17)

T6c2's first part (the user's cut of 2026-12-17, the guild's button the seam): §6.34's dialog
hosted in play over the map in place of its notice, as the University's (§6.32 "In play"). No
engine change: the view's `tavern` (TWN-TAV-002), `GameQuery::Rumour` (protocol v149) and
`TavernAnswer` (GAM-DEC-010) give every fact and command. No new recording of the original (the
dialog's are T6c1b's thirteen).

- **The hosting** (`MCL-STUB-7` narrowed): the engine's `Decision::Tavern` on the map is asked of
  the host at its opening (`Question::window`: `paint::hosts_window` takes `Notice::Tavern`) and
  hosted over the map, still under it (`crate::tavern_play`, `HostedWindow::Tavern`,
  `dialogs::host`), until it closes; then told closed as every hosted dialog (the map drawn whole
  at the close). `Notice::Tavern` stays the fallback where the dialog does not open (told).
- **The rumour:** asked of the session as the dialog opens (`Session::rumour`, `GameQuery::Rumour`,
  asked without waiting as the book's facts: a server's answer looked for at each pass,
  `Dialog::waits`); the dialog opens once it came, its clip's time 0 then. Made text by
  `h3_map_view::tavern::rumour` with the map file's own rumours (`paint::read_map` of
  `Session::map`: none where it does not read, a map's rumour then shown empty), a leader named
  by its typed name, else its colour's (§6.57; by its colour alone until T9).
- **The clip:** `TAVERN.BIK` from the installation's `Data/Video.vid`, else the repository's
  `original-data/tavern-videos.vid` (`crate::tavern::archives_of`, `clip_bytes`: T6c1b's
  harness's), decoded whole as the dialog opens in play's profile (`h3_view::clip::Video`), each
  frame given as the 24-bit picture `Open::clip_picture` names when it is first drawn; on
  §6.34's clock (`Open::frame`) by the host's milliseconds since the opening, the host woken at
  its next frame (`Open::next_change`, new in `h3_ui::tavern`, through `Dialog::due`); paused at
  an offer's right press, its next frame at once at the release (`Open::pause`, `resume`). None
  found: the slot bare, told in play's report.
- **The held view-only hero screen:** an offer's right press (`Answer::Held`) lays out
  `hero::tavern` with `tavern::facts` (§6.34's *provisional* facts) by `hero::layout` in the
  viewer's colours and the map's kind, drawn over the dialog until the right button's release or
  the left button's press or release, the mouse hidden (`popup_run_held`, §6.52; corrected at M6
  T8: this said the arrow stayed and only the right button ended it).
- **Recruit** (its click or Enter) is the session's `TavernAnswer::Hire` of the selected offer;
  **Cancel** (its click or Escape) its `Close`; the dialog closes with the engine's decision (none
  open after the answer). *Provisional*: a refusal is told in play's report and the dialog stays
  open, the decision with it (Recruit is disabled for each refusal the dialog knows: the engine's
  `Occupied`, a hero on the visitable tile, is the only one left, VCMI's, and no player reaches it:
  §6.57).
- **The hire on the map** (*provisional*, not recorded against the original): `map_tavern_hire`
  0x4D7890 puts the hero on the Tavern's visitable tile (`hero_place` 0x4D7900: facing right),
  then `visit_object`'s case 95 and `visit_and_update` draw the lists, the minimap, the status
  window and the resource bar again. Play tells it at the hosted close as a town screen's heroes
  come out (§7.24): `Closing::after` = `engine::town_after` of the engine's views at the opening
  and the close (the hired hero seen on its tile, the hero list's rows, the treasury), given only
  when a hero came; the hired hero's id noted for its walks (`come_out`, `note_come_out`, the loop
  run to the close); the visitor stays selected; the price also in the answer's gain from the
  record's events, as every notice's answer.
- **The Thieves' Guild's button** (and T): it goes down and clicks with its press sample, play's
  report names it, nothing opens: **`MCL-STUB-110`** (T6c2b lifts it).
- **The profile** (MCL-Q224 and MCL-Q225 answered (b) for play): play's `--bugs`, `Bugs::Fixed`
  by default: each hint shown at once, the second offer's portrait drawn after a missing first,
  the clip's frame 0 one period as every other (§6.34's fixed clock); the recordings keep
  `Bugs::Original`.
- **Sounds:** none of the dialog's own (§6.34's reading: no site in `tavern_dialog`, its
  procedure, hint, show or hide, nor in `visit_object`'s case 95, `map_tavern_visit` or
  `map_tavern_hire`); Recruit's, the guild's and Cancel's press `button.wav` through
  `h3_ui::press` (`Open::sounds`, played by play as its own buttons' through `Dialog::sounds`;
  the ledger's `button_press` 0x4568B8 row names the hosting); the town's hire's `buildtwn.82M`
  (`town_tavern_click` 0x5D83D1) M7's, its row's stub unchanged. `scripts/exe.py sounds --check`
  passes.
- **Over the town screen** (M7, sub2's inbox told): `tavern_play::Tavern` holds no session (each
  call lends it), as `university_play::University`; it opens on a `Decision::Tavern` and answers
  `TavernAnswer`, the town's case (its opening without a decision, `tavern::of`'s `visitor`, the
  hire as the town's command) M7's to add.
- **Played:** `clients/map/games/tavern.window.txt` (`--drawn-cursor`, on `tavern-red`'s map; play's
  game draws its own offers, Synca and Alkin, and the text rumour 93): Up toward the Tavern, the
  dialog with its clip; Recruit's and the guild's hints at once; the guild's click and T nothing;
  Cancel (the engine's `Close`); Up again, the second offer selected, the first's hero screen held
  and released; Enter (the engine's `Hire` of the first): Synca on the Tavern's entrance, two
  heroes in the list, 17 500 gold on the bar. Every frame read back exact (the log's "M6 T6c2a").
- **Left:** T6c2b (the guild's button at level 0, `MCL-STUB-110`); the town's Tavern (M7); the map
  after a hire and the held screen's cursor recorded against the original; a rumour of another
  kind than a text's in play (unit-tested in T6c1b).

## 6.36 The Thieves' Guild from the map Tavern's dialog (M6 T6c2b, 2026-12-17)

T6c2's second part (the user's cut of 2026-12-17 at the guild's button; `MCL-STUB-110` lifted):
§6.34's button 11 (and T) opens M7's Thieves' Guild window (design-m7 §7.41 to §7.44) over the
map Tavern's dialog in play. No engine change: `GameQuery::ThievesGuild` (protocol v74, TWN-TAV-007)
answers a level-0 guild while the viewer's open decision is a map Tavern's and it owns no Tavern
(`h3_game::town::thieves::guild_level`).

- **Read** (`tavern_dialog_proc` 0x5D7BE0 to 0x5D7C48, again): `thieves_guild_new` with −1 (the
  viewer's tavern count, `player_tavern_count`: its towns with a Tavern or the Castle's
  Brotherhood; a map Tavern counts nothing), kept in 0x6AA62C, `videos_pause` 0x5977A0, run modal
  (vtable +0x18 with 0), `videos_resume` 0x597850, deleted (vtable +0 with 1); then the procedure
  returns 1: **no redraw of its own and no clip restarted** (the held hero screen's case, 0x5D7D8C,
  restarts the clip when none runs and redraws the dialog whole; the guild's does neither). An
  owned town's standard set has a Tavern in both the original (`town_buildings_setup` 0x5C08C0) and
  the engine (TWN-SET-003), so a level-0 guild needs the viewer's towns built without one (chosen
  buildings): the tavern set's `tavern-red` gives level 1.
- **The query** (`Session::thieves_guild`, `GameQuery::ThievesGuild`): asked at the button's click
  without waiting, as `Session::rumour` (play's `Viewed`: `hot.ask`; a server's answer looked for
  at each pass, `Dialog::waits` meanwhile; inputs dropped while it is asked); `None` answered: told
  in play's report, nothing opens (as the stub did).
- **The hosting** (`crate::tavern_play`): M7's window made session-less (`crate::thieves_play::Guild`,
  each call lending the session; `thieves_play::Hosted` is it over the map with its session, the
  Den's as before), opened over the dialog with the engine's guild (`Guild::open`: the facts by
  `thieves_play::facts` from the view, the kingdom bar the view's), its hover, Exit (its click or
  Enter) and right presses its own (a skill's description, the own best hero's screen, the own best
  creature's dialog), its press sample and report lines passed on, the cursor hidden while its
  right press holds; the dialog drawn under it (the window covers the screen). The dialog's clip
  paused as the window opens (`Open::pause`) and resumed at its Exit (`Open::resume`: its next
  frame at once); the dialog's `Fixed` takes the town's layout (`town`: the window's and the
  kingdom bar's, play's `town_tables`). *Provisional* (not recorded against the original: the
  window at level 0 is, as a still): the clip paused once the answer came (the original builds the
  window at once); the window given the mouse's point as its first input (as play's host gives a
  hosted dialog's); at the window's close **the dialog redrawn whole** (`h3_ui::tavern::Open::redrawn`,
  new, common, additive: the status line's text on the screen, the screen the window covered drawn
  again by the window manager; the item last entered kept, the dialog's own +0x64/+0x68, so the
  next move off the button writes the line again); a window that fails to open told, the dialog
  left as it was.
- **Recorded** (`h3map.py thieves`, the runbook's "The Thieves' Guild's stills"): `opens =
  "map-tavern"` (Red's one hero's arrow `step` onto a map Tavern's entrance, the tavern dialog's
  button 11 clicked at its box's middle, `thieves_guild_button`, the clip running), on the new
  situation `map/town/situations/thieves-map-tavern.toml` (`tavern-red`'s map with Red's town of
  chosen buildings, the Town Hall and a Fort; Blue two towns and a hero, Green no town and two
  heroes). The still `map-tavern` (digest 61d41c0eef657614) **exact twice** (`new`, then `ok`, the
  kept part the same): level 0, two rows (towns: Blue, Red, Green; heroes: Green, then Red and
  Blue's run of two), no part, the hovers on the flags and an empty place none, Exit's its name.
  **Ours drawn from the engine's guild** (`h3-map-view thieves`, `thieves_window::engine_facts`:
  the situation begun by the engine, Red's hero stepped onto the Tavern, the engine's answer to
  `GameQuery::ThievesGuild` made facts by play's `thieves_play::facts`, its level, columns and
  places checked against the kept part's, which at level 0 the map alone decides): `drawn --only
  thieves-map-tavern` **exact**, ours' digest recorded in `town/kept/drawn.txt`, `same` after.
- **Sounds:** none of the window's own nor of the button's case (`scripts/exe.py sounds`: no site
  in `thieves_guild_new` 0x5C8190, its fill 0x5DDA10, `tavern_dialog_proc`'s case 11,
  `videos_pause` or `videos_resume`); the guild's button's press and the window's Exit's (by the
  mouse or Enter) `button.wav` through `h3_ui::press` (`Open::sounds`, `thieves_play::Guild::sounds`,
  `Dialog::sounds`); the ledger's `button_press` 0x4568B8 row names the hosting; `scripts/exe.py
  sounds --check` passes.
- **Over the town screen** (M7, sub2's inbox told): `tavern_play::Tavern` holds the guild's window
  itself, so a town's Tavern hosted by it (its `Fixed` with the town screen's layout) opens the
  same window at the levels the engine answers there (1 to 4 by the viewer's Taverns); any other
  dialog may host `thieves_play::Guild` with the session lent at each call.
- **Played:** `clients/map/games/tavern.window.txt` moved to the still's situation (`tavern-red`'s
  town has a Tavern: level 1) and extended: the guild's button opens the level-0 window over the
  dialog (the clip paused), the flag's and Exit's hovers, Exit back to the dialog (its clip
  running), T and Enter the same; then T6c2a's Cancel, held hero screen and hire as before. Every
  frame read back exact (the log's "M6 T6c2b").
- **Left:** the return to the dialog recorded against the original (the clip's resume, the
  whole redraw, the hover after it); the town's Tavern (M7); §6.35's "Left" otherwise.

## 6.37 The Trading Post's market window (M6 T6d1, read 2026-12-17)

T6d's first piece (T6d cut at its start with the user by map object: the queue's T6 entry). Read
whole: `market_window_run` 0x5EA130 again, screen 0's `market_resources_create` 0x5DF5F0,
`market_resources_redraw` 0x5EA6E0, `market_resources_proc` 0x5ECFE0 (E08 T127a1's reading of its
rates kept), its bar's callback `market_resources_bar` 0x5E1600 and its hint
`market_resources_hint` 0x5ED3A0; screen 1's `market_transfer_create` 0x5E16C0,
`market_transfer_redraw` 0x5EAF50, `market_transfer_proc` 0x5ED550, `market_transfer_bar`
0x5E3670 and `market_transfer_hint` 0x5ED850; `trading_post_trade` 0x5EA0C0 and the visit's case
99 (0x4AA2CE); the two screens' vtables (their +0x2C `dialog_right_click` 0x5FF790); the hints'
groups of `help_text_load` (`market_hints` 0x6A5868: Help.txt 595 to 600; `market_transfer_hints`
0x6A53A8: 603 to 607); the scroll bar's vtable 0x641D50 (+0x24 `scrollbar_enable`, +0x34
`scrollbar_reset`, +0x38 `scrollbar_set_value`). The engine agreed with every rule the window
shows: its lots are the procedures' rates (`market_per_unit` 1 a lot of one given for `rate`
wanted, 0 of `rate` given for one wanted), its recipients the window's list, the slider's most
the treasury over a lot's given count (the view says the client draws it: `market_view`'s
comment); no question opened.

- **The window** (each screen its own dialog, built, run modal and deleted by
  `market_window_run`, the next screen the window manager's +0x38): at **(100, 3)** whoever opens
  it (the globals 0x6AAA9C and 0x6AAAA0 the creates' x and y), 601 × 593 with a shadow (0x12),
  the arrow cursor set and shown; the background in the viewing player's colours (0x200/0xD to
  item 0 alone). Items in the executable's order (both creates):
  - **Screen 0** (`TPMrkReS.pcx`): 1 the title (0, 15, 601, 30) `bigfont.fnt` colour 7 centred; 2
    the trader's words (319, 47, 250, 77) `smalfont.fnt` colour 1 **centred both ways** (5); 3
    and 11 the pair's pictures (`resource.def` at (141, 457) and (429, 457)); 4 and 12 the pair's
    amounts (124, 497) and (411, 497), 66 × 20; 14 and 15 the panels' headers (28, 140) and
    (317, 139), 257 × 20; 5 **Trade** `TPMrkB.def` (306, 520); 17 the transfer's button
    `TPMrkBu1.def` (18, 521), 18 the artifacts' `TPMrkBu2.def` (18, 451), 20 the creatures'
    `TPMrkBu4.def` (515, 451); 7 **Max** `TPMrkBu6.def` (228, 520); the left panel: 21 to 27
    `resource.def` frames 0 to 6 at x 58, 141, 223 and y 190, 269 (gold (141, 348)), 35 to 41
    the treasury's counts 66 × 20 at x 41, 124, 207 and y 230, 309, 388, 28 to 34 the frames
    `TPMrkSe1.pcx` 74 × 70 at x 37, 120, 203 and y 180, 259, 338; the right panel the same 288
    to the right (the third column 289, 287 and 288: x 346, 429, 512; 328, 411, 494; 325, 408,
    491), its labels 77 to 83 the rates, its frames 63 to 69; 6 **the bar** (a horizontal bar not
    blue at (231, 490), 137 × 16, eleven ticks, its callback 0x5E1600, no page, no keys:
    `iGPCrDiv.def` over `slider.pcx`); 146 `StatBar.pcx` and 147 the status line (8, 568, 585,
    18); **OK** 0x7802 `iOk6432.def` (515, 520) with **Enter and Escape** (the window's end).
  - **Screen 1** (`TPMrkPtS.pcx`): 1 and 2 as screen 0's but the trader's words at (33, 47); 3 the
    resource's picture (141, 457); 13 the recipient's flag `crest58.def` 58 × 64 (416, 451); 4
    the amount (124, 497); 12 the recipient's name (411, 517); 14 (28, 140) and 15 (317, 48); 5
    Trade; 16 the resources' button `TPMrkBu5.def` (515, 451); 18 the artifacts' (18, 451); 7
    Max; the left panel as screen 0's; 49 to 55 the recipients' flags `crest58.def` at (333, 84),
    (416, 84), (499, 84), (333, 202), (416, 202), (499, 202), (416, 320), their names 77 to 83 5
    left and 67 below, their frames 70 to 76 `TPMrkSe2.pcx` 72 × 91 7 left and 3 above; the bar
    (its callback 0x5E3670), 146, 147 and OK as screen 0's.
- **Max's picture is `TPMrkB.def`'s arrows** (observed: `open`, `press-max`, every recording):
  `TPMrkBu6.def`'s three frames are named `TPMrkXbn.pcx`, `TPMrkXbs.pcx`, `TPMrkXbd.pcx`, the
  names of Trade's `TPMrkB.def`'s frames 3 to 5 (its six: the handshake's three, then the
  arrows'), and the game draws Max with the arrows' pixels in `TPMrkBu6.def`'s own golden palette
  (its own pictures, a pair of scales, never show): a DEF's frame is taken by its name from the
  DEF loaded first with that name, and Trade's is created before Max in each screen
  (*provisional* as a rule of the loader, not read; the recordings exact with it). The client's
  batch does the same for that pair (`h3_map_view::batch::FRAMES_BY_NAME`).
- **The redraw** (each pick, the bar's report, Max, Trade, a screen's button; at the opening
  without the screen's show): item 2's words (screen 0: GENRLTXT 158 with a pair: the wanted
  count, its unit word (161 above 1, else 162), the wanted name, the given count, its unit word,
  the given name; else 163 after a trade, 164 before; screen 1: 166 with a pair (the resource's
  name, the recipient's colour's), else 167 after a transfer, 168 before); the title by the kind
  (0 GENRLTXT 159, 1 160, 3 the object name 213; 2 none, the buffer's text: no kind 2 reaches
  these screens); 14 GENRLTXT 271, 15 169 (screen 0) or 170 (screen 1). **A pair** (both picked
  and, on screen 0, different): Trade, Max and the pair's items shown and enabled (0x200/5 with
  6, 0x200/6 with 0x1000), the bar enabled (`scrollbar_enable` 1); the pair's pictures (the
  given; the wanted, or the recipient's flag in its colour and its name) and amounts (the given
  the lots × the lot's given count, the wanted the lots × its wanted count). **No pair** (nothing
  picked, one side, or one resource twice): Trade and Max **disabled** (0x1000: their frame 2;
  still taking the hover), the pair's items **hidden** (0x1006 cleared: neither drawn nor taking
  the mouse), the bar's value 0 and disabled (0x1000; drawn darkened, 0x5FE800). The screens'
  buttons: on screen 0, 18 and 20 shown only for a kind other than 1 and 3 with a hero in a
  Tower, Dungeon or Stronghold town with its building (E09-trades §2.2; a Trading Post hides
  both), 17 never touched; on screen 1, 18 the same, 16 never. The left panel: its 21 items
  shown, the counts the current player's treasury, each frame **drawn only around the given
  resource (bit 4) but taking the mouse always (bit 2)**. Screen 0's right panel the same, its
  frames around the wanted, each label the rate against the given resource: none picked empty,
  the given itself GENRLTXT 165 ("n/a"), else "%d" of the wanted count where a lot gives one or
  more for one, "1/%d" of the given count where it takes more than one (the literal 0x68C5DC).
  Screen 1's right panel: a row per recipient (its name, its flag in its colour's frame, its
  frame taking the mouse), the rest hidden and taking none; the frame drawn around the
  recipient picked. The counts' y set again each time (0x200/0x35, `market_count_rows`).
- **The picks** (the procedures' 0x200/0xC: **at the press**, no sample): a left frame the given
  resource, a right one the wanted (screen 0) or a recipient's frame the recipient (screen 1).
  The same pick again does nothing (no redraw). With both sides picked, the lot and the most:
  the rate (E08-trades §4; screen 1 one for one), `market_most` the given resource held over the
  lot's given count (the transfer: the whole stock), the bar reset to most + 1 ticks (its value
  0, `scrollbar_reset`) and the amount 0 — **a lot either way**: the original's slider counts
  the wanted units when a lot gives one for several and the given units when it gives several
  for one, each a lot (the engine's `MarketAnswer::Trade { lots }`).
- **The bar** (`h3_ui::scrollbar`'s horizontal bar): its reported value the amount, then the
  redraw. **Max** the amount the most, the bar's value with it. **Trade** with an amount of 0
  nothing; else the trade (the given less, the wanted more, whole lots) or the transfer (the
  current player's less, the recipient's more, 1 : 1), both picks cleared, the trade's flag set
  (the bargain's words) and the redraw; the window stays open. The amount, the most and the
  rate stay in their globals until the next pair (none shows).
- **The screens' buttons** (16 + n: screen n): the picks cleared, the trade's flag cleared, the
  redraw, the dialog ended; the next screen's dialog built new (its bar's eleven ticks, nothing
  picked, the welcome).
- **The hover** (each procedure's type 4: the items' dispatch, then on entering another item than
  the dialog's last, +0x64 on screen 0, +0x88 on screen 1 (screen 0's never set: the dialog's
  0x68 bytes from the heap), its hint; 0x5ED3A0, 0x5ED850): the newest item holding the point
  that takes the mouse (a hidden frame, a disabled Trade, Max or bar too), its hint into item 147,
  items 146 and 147 drawn and **the line shown at once**: Trade's, Max's, the screen buttons'
  and OK's (screen 0's Help.txt 595 to 600, screen 1's 603 to 607), a resource frame's the
  resource's name (RESTYPES), a recipient's GENRLTXT 198 with its colour's name (PlColors);
  any other item, and off the window (none), empty.
- **The right button:** both screens' vtables keep `dialog_right_click` 0x5FF790, and no item has
  a right-click text or a hint of its own: **nothing** (recorded: `rpress-trade`, `rpress-give`).
- **Keys:** OK's Enter and Escape (its hotkeys 0x1C and 1); none else (the bar has no keys).
- **The press sample** (`button_press` 0x4568B8's `button.wav`): Trade's, Max's, the screens'
  buttons' and OK's as each goes down (the mouse's press, back over it while held, the key's
  down); none for a disabled one, a pick (a picture's press: the procedures play nothing) or the
  bar.
- **Sounds:** `button.wav` at each DEF button's down (`button_press` 0x4568B8, the ledger's row
  built: `h3_ui::press` through `h3_ui::market::Open::sounds`); the window's own procedures, its
  redraws and the bar play nothing (`scripts/exe.py sounds`: no site from 0x5DF5F0 to 0x5EE890).
- **Seen** (the recordings): the window as it opens with no item entered (the status line empty,
  the arrow cursor), the hover as read (a disabled Trade's and Max's hints; the bar's and the
  background's none; off the window the line emptied: a parked pointer empties it, so the
  hovers keep theirs); the picks drawn at the press; the bar's arrows and a press in its track
  (the thumb dragged to the mouse, the amount its tick); the disabled controls in their frame 2
  and the disabled bar darkened; a right press nothing; the colours' names with their first
  letter upper-cased (`player_colour_names` as loaded, PlColors.txt's lower case: the map's
  `finds::colour`). A first run differed only in Max's box (the frames by name, above) and, on
  screen 1, in the names' first letter: both fixed before the kept runs.
- **Recorded** (`h3map.py market`, the runbook's "The market"; `clients/map/market/`, each twice,
  every box exact, 0 pixels differing): two situations, `market-post` (Red's hero below a
  Trading Post at Normal's start, Blue's and Green's heroes the recipients) and `market-poor`
  (Impossible's start: nothing to give). Forty-seven recordings: screen 0's `open`; the hovers
  `hover-give`, `-take`, `-trade`, `-max`, `-transfer`, `-ok`, `-bar`, `-off`; the picks
  `given`, `wanted`, `pair`, `pair-same`, `pair-again`; the bar `max`, `bar-right`, `bar-left`,
  `bar-track`; `trade`, `trade-zero`, `poor`; the presses `press-trade`, `press-max`,
  `press-disabled`; the right presses `rpress-trade`, `rpress-give`; screen 1's `transfer`, its
  hovers `transfer-hover-player`, `-empty`, `-resources`, `-trade`, `-ok`, its picks
  `transfer-resource`, `-player`, `-pair`, its bar `transfer-max`, `transfer-bar`,
  `transfer-trade`, `transfer-poor`, `transfer-press-resources`, the screens' buttons
  `transfer-back`, `trade-transfer` (a trade, then screen 1's welcome); five closing ones compared
  by Red's treasury after and each colour's change: `trade-closed` (20 wood for 1 500 gold),
  `transfer-closed` (10 sulfur to Green), `leave-enter`, `leave-escape`, `transfer-escape`.
- **Not recorded:** the town's (`town_marketplace_trade`: M7's, the town screen's harness), a
  window of kind 0 with the artifacts' or the creatures' button (T6d3, M7), a press and a release
  apart over two items, a drag of the thumb with the button held (`bar-track` presses and
  releases at one point), the turn's time expiring with the window open, a network game's
  message to a human recipient (0x5ED610).
- **Built** (E24 M6 T6d1, *provisional*, the agent's choices): **`h3_ui::market`** (common,
  additive): `MarketLayout` (the layout's `[market]`), `Screen` (`Resources`, `Transfer`: T6d2
  and T6d3 add theirs; `buttons` each screen's), `Lot` (`label`), `Market` (the host's facts: the
  title, the buttons shown as `(on, to)` pairs, the treasury, the lots by pair, the recipients'
  colours), `Hints`, `Texts`, `layout` (a screen's items in the executable's order, the bar an
  area in its place), `Open` (`hover` by the newest item taking the mouse, hidden frames and
  disabled controls too, off the window none; `press` a pick at the press, the bar, a button
  through `h3_ui::input`; `moved`, `release`, `right_release`, `key` (Enter and Escape OK's),
  `key_up`; `traded` and `treasury` the host's view after an answer; the screens' buttons
  switch inside; `draws` with the bar darkened while disabled; `Answer::Trade`, `Transfer`,
  `Leave`), `PLACE`, `SIZE`. **`h3_map_view::market`**: the keys `map.market.*` (GENRLTXT 158 to
  170, 198, 271; Help.txt 595 to 600, 603 to 607), `market`, `screen`, `first_screen` and `drawn`
  (every screen of the view built), `treasury`, `of` (the view's lots, offers, recipients by
  colour, names, hints), `open`, `Open` (the engine's commands, `after`, a press's and a release's
  move).
  `h3_map_view::batch::FRAMES_BY_NAME` (`TPMrkBu6.def` drawn with `TPMrkB.def`'s frames by name).
  `h3-map-view market` (the harness's ours).
- **In play** (`MCL-STUB-7` narrowed): the engine's `Decision::Market` of a market whose every
  screen the client draws (a Trading Post's) is hosted over the map in place of its notice
  (`Notice::Trade`, a new notice: `Notice::of` gives it for such a market, `paint::hosts_window`
  hosts it; `crate::market_play`, `HostedWindow::Market`): Trade the session's
  `MarketAnswer::Trade` or `Transfer` (the window given the view after it: the picks cleared and
  the counts), OK, Enter and Escape its `Leave` (the decision closed, no closing answer after
  it); a Black Market's and a Freelancer's Guild's `Decision::Market` keep `Notice::Market`.
- **Left:** screen 4 (T6d2: the Freelancer's Guild), screens 2 and 3 (T6d3: the Black Market, a
  town's artifacts sold for M7), the town's Marketplace on the town screen (M7's T6e,
  `QUEUE-ARCHIVE.md`'s inbox), the turn's time's close.

## 6.38 The Freelancer's Guild's market window (M6 T6d2, read 2026-12-20)

T6d's second piece (the user took it whole: read, drawn, recorded and in play). Read whole:
`market_sell_creatures_create` 0x5E7C80, `market_sell_creatures_redraw` 0x5EC550,
`market_sell_creatures_proc` 0x5EE890 again, its bar's callback `market_sell_creatures_bar`
0x5E9C60 and its hint `market_sell_creatures_hint` 0x5EEBD0, `market_creature_rate` 0x5ECE80 again;
the hints' group of `help_text_load` (`market_sell_creatures_hints` 0x6A7E98: Help.txt 624 to 628,
the group after screen 3's 617 to 621), the counts' rows (`market_sell_count_rows` 0x68C4C0), the
title's text (`bldgspec_names` row 70), the screen's vtable 0x643AE8 (+0x2C `dialog_right_click`
0x5FF790 as screens 0 and 1), `creature_dialog` 0x4C6C50's arguments from the procedure. **The
engine agrees with every rule the window shows:** a lot is `market_creature_rate`'s (one creature
for `rate` units: the engine's `Lot { give: 1, take: rate }`; `rate` creatures for one unit:
`Lot { give: rate, take: 1 }`), the slider counts lots either way (creatures in the first case,
units in the second: `MarketAnswer::Sell { slot, take, lots }`), its most the stack's count less
one when the army has one stack, over the lot's creatures (the engine's `check_sale`: lots × give
at most the count, the lone stack never sold whole: `MarketError::LastCreature`); the view gives
the lots by slot (`MarketWindow::sales`) and the army (the hero's own), the client draws the most
as T6d1's. No question opened.

- **The window** (screen 4, at (100, 3), 601 × 593 with a shadow, as §6.37's): items in the
  executable's order: 0 `TPMrkCrS.pcx`; 1 the title (0, 15, 601, 30) `bigfont.fnt` colour 7
  centred; 2 the trader's words (319, 47, 250, 77) `smalfont.fnt` colour 1 centred both ways; 11
  the wanted resource's picture `resource.def` (429, 457); **10 the given creature's portrait
  `twcrport.def` 58 × 64 (128, 450)**; 4 the given count (124, 518) and 12 the units (411, 497), 66
  × 20; 14 the army's header (28, 93) and 15 the right panel's (317, 139), 257 × 20; 5 **Trade**
  `TPMrkB.def` (306, 520); **16 `TPMrkBu5.def` (515, 451) to screen 0 and 17 `TPMrkBu1.def` (18,
  521) to screen 1**; 7 **Max** `TPMrkBu6.def` (228, 520) (its frames `TPMrkB.def`'s by name, as
  §6.37's); 35 to 41 the slots' counts 66 × 20 (created at screen 0's places, x 41, 124, 207; the
  redraw sets their y, below); 42 to 48, 77 to 83 and 63 to 69 screen 0's right panel (the
  resources' pictures, their rates, their frames `TPMrkSe1.pcx`) at its places; **132 to 138 the
  slots' portraits `twcrport.def` 58 × 64** at x 45, 128, 211 and y 123, 221 (the seventh (128,
  319)), **139 to 145 their frames `TPMrkSe4.pcx` 72 × 90**, 7 left and 3 above; 6 the bar (§6.37's:
  (231, 490), 137 × 16, eleven ticks, not blue, no page, no keys; its callback 0x5E9C60); 146
  `StatBar.pcx` and 147 the status line (8, 568, 585, 18); OK 0x7802 `iOk6432.def` (515, 520)
  with Enter and Escape. No buttons 18 to 20; no kingdom's panel (no treasury shows).
- **The redraw** (each pick, the bar's report, Max, Trade, a screen's button; at the opening
  without the show): item 2 **GENRLTXT 270** with a pair ("…%d %s of %s for %d %s.": the units a
  lot gives, their word 161 above 1 else 162, the resource's name, the creatures it takes, the
  creature's **singular name for one and its plural for more**, the records' +0x14 and +0x18),
  else 163 after a trade, 164 before (§6.37's); 1 the title **BLDGSPEC's row 70 (the Stronghold's
  building 21: "Freelancer's Guild") whatever the kind** (a town's guild too); 14 **GENRLTXT 273
  with the hero's name** ("%s's Creatures"); 15 GENRLTXT 169. **A pair** (a slot and a resource):
  Trade, Max, items 4, 11, 12 and 10 shown and enabled, the bar enabled; 10 the slot's creature +
  2, 4 the creatures (the lots × the lot's creatures), 11 the resource, 12 the units (the lots × the
  lot's units). **No pair:** Trade and Max disabled, 4, 11, 12 and 10 hidden, the bar's value 0
  and disabled (§6.37's). **Kind 3 hides 16 to 19** (a town's, kind 0, keeps 16 and 17 as created).
  **Each slot:** its frame hidden and inert, then a count of 0 hides its portrait and count (inert:
  an empty slot neither shows nor takes the mouse); else the frame takes the mouse, the portrait
  (the creature + 2) and the count shown, the count's y **`market_sell_count_rows`' 191, 191, 191,
  289, 289, 289, 387** (0x200/0x35, the item's +0x1A); the frame drawn around the given slot
  alone. **Each resource:** its picture, frame and rate shown, the rate empty without a slot, else
  the lot's ("%d" of the units for a lot of one creature, "1/%d" of the creatures else, a rate of 1
  "1"; **no "n/a"**); the frame drawn around the wanted alone.
- **The picks** (0x200/0xC: at the press, no sample): a slot's frame (139 to 145, a slot with a
  creature) the given slot, a resource's frame (63 to 69) the wanted; the same again nothing;
  with both the lot and the most (`market_creature_rate`: the most the count less one when
  `army_stack_count` is 1, over the lot's creatures), the bar reset to most + 1 ticks, the amount 0.
- **The bar, Max and Trade** (§6.37's): the bar's value the amount (0x5E9C60); Max the most;
  Trade with an amount of 0 nothing, else the sale (the slot less the lots × creatures, the current
  player's treasury plus the lots × units), **a slot sold to 0 emptied** (its creature −1: hidden
  at the redraw), both picks cleared, the trade's flag set (163), the window open.
- **The screens' buttons** (16, 17 at kind 0): the picks and the flag cleared, the dialog ended
  with screen 0 or 1 (§6.37's).
- **The hover** (type 4 on entering another item than the dialog's +0x64, 0x5EEBD0): Trade's,
  Max's, 16's, 17's and OK's hints (Help.txt 624 to 628), a resource's frame its name, **a slot's
  frame its creature's plural**; any other item (an empty slot's place: the background) and off
  the window none; the line drawn and shown at once (§6.37's).
- **The right button:** 0x200/0xE (`dialog_area_message`: a right press inside a picture taking
  the mouse) on a slot's frame calls **`creature_dialog` with the hero's army and slot, no town, at
  (119, 20), no Dismiss and its right-click flag: the map's creature dialog held while the button
  is** (`dialog_show_held`; the hero screen's, `h3_ui::stats` `Form::Map`, in the hero's owner's
  colours); any other item nothing (`dialog_right_click` with no text).
- **Keys:** OK's Enter and Escape; none else.
- **The press sample** (`button_press`'s `button.wav`): Trade's, Max's, 16's, 17's and OK's as each
  goes down; none for a disabled one, a pick, the bar or a right press.
- **Sounds:** `button.wav` at each DEF button's down (`button_press` 0x4568B8: Trade, Max, 16, 17,
  OK; none for a disabled one), the ledger's row built (`h3_ui::press` through
  `h3_ui::market::Open::sounds`); the screen's procedure, redraw, bar and hint play nothing, nor
  `creature_dialog`'s held form (`scripts/exe.py sounds`: no site in them).
- **Seen** (the recordings): every reading above as read; **every recording exact at its first
  run** (nothing to fix): the counts at `market_sell_count_rows`' y; the slots' portraits at the
  creature + 2; an empty slot neither drawn nor hinted (its place the background's); the rates the
  given slot's lots and none without one; the offer's singular for one creature and plural for
  more; the held creature dialog over the window at (119, 20), 298 × 311, the Harpies' with
  Lorelei's specialty, the window's status line keeping the slot's hint under it; a stack sold
  whole hidden at once; the lone stack's most one less.
- **Recorded** (`h3map.py market`, `clients/map/market/`, each twice, every box exact, 0 pixels
  differing): two situations, `market-guild` (Red's Lorelei below a Freelancer's Guild at Normal's
  start, Harpies × 10, a Beholder, Troglodytes × 20) and `market-lone` (five Troglodytes alone).
  Thirty-eight recordings: `guild-open`; the hovers `guild-hover-slot`, `-empty`, `-take`,
  `-trade`, `-max`, `-ok`, `-bar`, `-off`, `-trade-on`; the picks `guild-given`, `-wanted`,
  `-pair`, `-pair-units`, `-pair-again`; the bar `guild-max`, `-bar-right`, `-bar-left`,
  `-bar-track`; `guild-trade-zero`, `guild-trade`, `guild-sold-whole`, `guild-sold-hover`; the
  right presses `guild-rpress-slot` (the creature dialog held), `-rpress-take`, `-rpress-trade`;
  the presses `guild-press-trade`, `-press-max`, `-press-disabled`, `-press-ok`; `lone-pair`,
  `lone-wood`; six closing ones compared by Red's treasury after, each colour's change and the
  hero's army after (`army`): `guild-leave-ok`, `-leave-enter`, `-leave-escape`,
  `guild-trade-closed` (ten Harpies for 910 gold), `guild-sold-closed` (the Beholder for a wood),
  `lone-closed` (four Troglodytes for 140 gold, one kept).
- **Not recorded:** a town's guild (kind 0: its buttons 16 and 17, M7's town screen; the screen
  switch is the same code as §6.37's), a press and a release apart over two items, a drag of the
  thumb held, the pointer moved while the creature dialog is held, a right press on the given
  creature's portrait (item 10, its 0x200/0xE ignored), the turn's time expiring with the window
  open.
- **Built** (E24 M6 T6d2, *provisional* where the agent chose): **`h3_ui::market`** (common,
  additive): `Screen::Sell` (4; `buttons` 16 and 17), the ids `PORTRAIT`, `SLOT_PORTRAITS`,
  `SLOTS`, `ARMY_SLOTS`, `Stack`, `Market::army` and `sales` (by slot and resource),
  `Texts::guild`, `creatures`, `sales` and `plurals`, the layout's `creatures_background`,
  `portraits` and `slot_frame` (`[market]`), `layout` of screen 4 (the counts laid at the redraw's
  rows), `Open::right_press` (the slot a right press holds), `Open::army` (the army after a sale),
  `Answer::Sell`; a pair without a lot takes `Lot::ONE` and a most of 0 (*provisional*: the
  engine lists a lot for every stack of a creature with a cost). **`h3_map_view::market`**: the
  keys `map.market.title.guild` (BLDGSPEC 70), `.sale` (GENRLTXT 270), `.creatures` (273),
  `.sale-hint.*` (Help.txt 624 to 628); `Numbers` (a creature handle's original number: the
  battle's asset tables through the manifest), `army`, `of` and `open` with `(catalogue, numbers)`,
  `screen(MarketScreen::Sell)`; `Open::right_press`, `hold`, `holds` (the creature dialog laid out
  by the host, `crate::creature::open` unmodal at `HERO_SCREEN` in the viewer's colours: the hero
  screen's held one), its loop's rule while it is held (`popup_run_held`, §6.52: the left button
  ends it too, corrected at M6 T8), `draws` and `boxes` with it; `after` giving the window the army the view tells. A
  stack whose creature has no original number is left out of the army (*provisional*).
  `h3-map-view market` (the harness's ours: `slot:<k>`, the right press's held dialog, the `army`
  line at a guild's close); `h3map.py market` (`slot:<k>`, the first screen whichever, a held
  dialog the topmost box, the army compared, `market_army`).
- **In play** (`MCL-STUB-7` narrowed): a Freelancer's Guild's `Decision::Market` (screens `[Sell]`:
  `drawn`) is hosted over the map as the Trading Post's (`Notice::Trade`, `crate::market_play`):
  Trade the session's `MarketAnswer::Sell` (the window given the view after it: the army and the
  treasury, the picks cleared), a slot's right press the creature dialog held (play's
  `Key::RightButton`, `market_play::Market::hold`: `crate::hero::parts` and
  `h3_map_view::creature::open`; its `Fixed` now with the battle's tables and the manifest), OK,
  Enter and Escape its `Leave`; a Black Market's keeps `Notice::Market`.
- **Left:** screens 2 and 3 (T6d3: the Black Market, a town's artifacts sold for M7), the town's
  Marketplace and Freelancer's Guild on the town screen (M7's T6e, `QUEUE-ARCHIVE.md`'s inbox), the
  turn's time's close.

## 6.39 The Black Market's market window (M6 T6d3a, read 2026-12-21)

T6d3's first piece (T6d3 cut by the user at its start by screen: T6d3a the Black Market, screen 2,
read, drawn, recorded and in play; T6d3b the town's screen 3). Read whole:
`market_buy_artifact_create` 0x5E3730, `market_buy_artifact_redraw` 0x5EB6A0,
`market_buy_artifact_proc` 0x5ED9E0 again and its hint `market_buy_artifact_hint` 0x5EDDD0 (new;
no bar, so no bar's callback); `black_market_trade` 0x5EA100 and `market_window_run`'s case 2
again (0x64 bytes, the opening's redraw without the show); the hints' group of `help_text_load`
(`market_buy_artifact_hints` 0x6A7DA8: Help.txt 610 to 614); the title's texts (GENRLTXT 350 at
kind 2, `bldgspec_names` row 22 at kind 0); `artifact_box` 0x4D9A00 as the right press calls it.
**The engine agrees with every rule the window shows:** an entry's price per resource is the
view's (`MarketWindow::stock`, `StockEntry::prices`: `MarketParams::artifact_price` at the
window's count, the original's round(f32(cost / f32(w(r) × A))) for the human), a sold entry none
(`StockEntry::artifact` none); a Trade buys one (`MarketAnswer::Buy { entry, pay }`), the price
against the treasury (`CannotPay`), the artifact to the first worn position that takes it, else the
backpack (`HeroChange::AddArtifact`: the original's `hero_give_artifact`), the entry sold for every
later visit (ADV-MKT-007). **One question (MCL-Q227):** the engine refuses before paying a purchase
for a hero with no room (A-46 fixed, `ADV-QUIRK-48`, E08 decision 366), where the original's
window pays and loses the artifact; the window then as it was (answered (a) by the user, below).

- **The window** (screen 2, at (100, 3), 601 × 593 with a shadow, as §6.37's): items in the
  executable's order: 0 `TPMrkAbS.pcx` (its "Qty to trade" arrow drawn in it); 1 the title (0, 15,
  601, 30) `bigfont.fnt` colour 7 centred; 2 the trader's words **(319, 50)**, 250 × 77,
  `smalfont.fnt` colour 1 centred both ways; 3 the paying resource `resource.def` (141, 457); **8
  the artifact `artifact.def` 44 × 44 (424, 448)**; 4 the price (124, 497) and 12 the count (411,
  497), 66 × 20; 14 (28, 140) and 15 (317, 139) the headers, 257 × 20; 5 **Trade** `TPMrkB.def`
  **(268, 520)**; 16 `TPMrkBu5.def` (515, 451), 17 `TPMrkBu1.def` (18, 521), **19 `TPMrkBu3.def`
  (18, 451)** (to screens 0, 1 and 3); the left panel as screen 0's (21 to 27, 35 to 41, 28 to 34);
  **56 to 62 the stock's artifacts** `artifact.def` 44 × 44 at x 341, 424, 506 and y 182, 261 (the
  seventh (424, 340)), **77 to 83 their prices' labels** at screen 0's rates' places, **63 to 69
  their frames** `TPMrkSe1.pcx` at screen 0's right frames'; 146 `StatBar.pcx`, 147 the status line;
  OK 0x7802 `iOk6432.def` (515, 520) with Enter and Escape. **No Max, no bar.**
- **The redraw** (each pick, Trade, a screen's button; at the opening without the show): item 2
  **GENRLTXT 268** with a pair ("I can offer you the %s for %d %s of %s.": the artifact's name,
  `market_rate` (the price), GENRLTXT 162 for a rate up to 1 and 161 above, the resource's name),
  else 163 after a trade, 164 before (§6.37's); 1 the title by the kind: **GENRLTXT 350 ("Black
  Market") at kind 2, BLDGSPEC's row 22 ("Artifact Merchants") at kind 0** (kinds 1 and 3 never
  reach it: the buffer's text); 14 GENRLTXT 271, 15 169. **A pair** (a resource and an entry):
  **Trade enabled while `market_amount` is 1** (the price held), else disabled (shown, its frame 2);
  items 3, 4, 8 and 12 shown and enabled: 3 the resource, 4 the amount × the price (the price, or
  **0** with too little), 8 the artifact, 12 the amount (**1 or 0**). **No pair:** Trade disabled,
  3, 4, 8 and 12 hidden (0x1006 cleared). Kinds 2 and 3 hide 16, 17 and 19; others show and enable
  them. Then the left panel as screens 0's and 1's (the treasury's counts at `market_count_rows`'
  y, the frame around the given resource alone) and **the stock:** an entry with an artifact its
  picture (the artifact's frame) and label shown, its frame taking the mouse, the label **"1/%d" of
  its price in the given resource** (`market_rate_format` 0x68C5DC; 0 for a price of 0) or empty
  without one; **a sold entry (-1) its picture and label hidden and inert and its frame inert**
  (nothing shows, nothing takes the mouse there); the frame drawn around the wanted entry alone.
- **The picks** (0x200/0xC: at the press, no sample): a resource's frame (28 to 34) the paying
  resource, an entry's (63 to 69; a sold one's takes no press) the wanted; the same again nothing.
  With both: `market_per_unit` 0, the price into `market_rate`, `market_most` the treasury over it,
  **`market_amount` 1 when the treasury holds the price, else 0**; a price of 0 (no cost, or a rate
  of 0: E09 T52's zero branch, a town at no Marketplace) the price and the most 0 and the amount 1.
- **Trade** (0x200/0xD on 5) with an amount: the price paid from the current player's treasury,
  `hero_give_artifact` (the hero, the artifact, its question's and goal test's flags set: SoD's
  combination question, §6.13; its result not tested: A-46), **the entry -1**, both picks cleared,
  the trade's flag set (163), the window open; without an amount nothing.
- **The screens' buttons** (16, 17, 19 at kind 0): the picks and the flag cleared, the dialog ended
  with screen 0, 1 or 3 (§6.37's).
- **The hover** (type 4 on entering another item than the dialog's **+0x60**, never set: the heap's,
  as screen 0's +0x64; 0x5EDDD0): Trade's, 16's, 17's, 19's and OK's hints (**Help.txt 610 to
  614**: "Trade", "Trade resources", "Give resources to another player", "Sell artifacts", "Exit"),
  a resource's frame its name, **an entry's frame its artifact's name** (a sold one's none: its frame
  takes no mouse, the background's place); any other item and off the window none; the line drawn
  and shown at once (§6.37's).
- **The right button:** 0x200/0xE on an entry's frame (63 to 69; a sold one's takes none) calls
  **`artifact_box` with the artifact and the right button's flag: its description (`artifact_
  description_text`) in a box of style 4 at y 28, centred across, held while the button is** (the
  hero screen's, §6.9; no picture: a Spell Scroll never lies in a Black Market); any other item
  nothing (`dialog_right_click` with no text).
- **Keys:** OK's Enter and Escape; none else.
- **The press sample** (`button_press`'s `button.wav`): Trade's, 16's, 17's, 19's and OK's as each
  goes down; none for a disabled one, a pick or a right press.
- **Sounds:** `button.wav` at each DEF button's down (`button_press` 0x4568B8: Trade, 16, 17, 19,
  OK; none for a disabled one), the ledger's row built (`h3_ui::press` through
  `h3_ui::market::Open::sounds`); the screen's procedure, redraw and hint play nothing, nor
  `artifact_box`'s held box (`message_box` 0x4F6570: no site; `scripts/exe.py sounds`).
- **Seen** (the recordings): every reading above as read; **every recording exact at its first
  run** (nothing to fix): the seven at their places, the labels "1/5000" to "1/25000" in gold and
  "1/40" to "1/200" in wood, a pair with too little its 0 and 0 and Trade disabled, a sold entry
  neither drawn nor hinted nor picked, the bargain after a purchase, the held box of the Rib Cage at
  (240, 28), 320 × 192, the window's status line keeping the entry's name under it; the artifact
  worn on the feet, then a second for the feet into the backpack.
- **Recorded** (`h3map.py market`, `clients/map/market/`, each twice, every box exact, 0 pixels
  differing): one situation, `market-black` (Red's hero, a Knight with the Catapult alone, below a
  Black Market at Normal's start; **the engine's draw written into the original's record** before
  the step: the harness's `stock` line, `h3mem.write_black_market`: the Dragonbone Greaves, the
  Centaur's Axe, the Stoic Watchman at 5 000 gold, the Rib Cage at 7 500, the Boots of Speed at 15
  000, the Scales of the Greater Basilisk at 10 000, the Cape of Velocity at 25 000). Twenty-eight
  recordings: `black-open`; the hovers `black-hover-entry`, `-give`, `-trade`, `-ok`, `-off`; the
  picks `black-given`, `-given-wood`, `-wanted`, `-pair`, `-pair-poor` (the Cape: too little gold),
  `-pair-wood` (too little wood), `-pair-again`; `black-trade` (the Greaves bought: the entry
  emptied, the bargain), `black-sold-hover`, `-sold-given`, `-sold-click`, `black-backpack` (two
  bought, the gold to 0); the presses `black-press-trade`, `-press-disabled`; the right presses
  `black-rpress-entry` (the box held), `-rpress-give`, `-rpress-trade`; five closing ones compared by
  Red's treasury after, each colour's change and **the hero's artifacts after** (`artifacts`: the
  worn ones' numbers sorted, the backpack's in order; the original's hero's positions and backpack:
  `market_artifacts`): `black-leave-ok`, `-leave-enter`, `-leave-escape`, `black-bought-closed`
  (the Greaves worn, 15 000 gold), `black-backpack-closed` (the Greaves worn, the Boots of Speed into
  the backpack, 0 gold).
- **Not recorded:** a town's Artifact Merchants (kind 0: its title BLDGSPEC 22, the buttons 16, 17
  and 19, M7's town screen; the screen switch is §6.37's code); **a purchase that completes a
  combination in SoD** (the original's question, §6.13: play asks nothing, `MCL-STUB-111`); **a
  purchase for a hero with no room** (the original pays and loses the artifact; the engine refuses:
  MCL-Q227); a price of 0 (the zero branch: no Black Market's artifact costs less than 500); a press
  and a release apart over two items; the turn's time expiring with the window open.
- **MCL-Q227 (answered (a) by the user, 2026-12-21: as built):** the engine refuses a purchase
  the original makes (a hero with every worn position for the artifact taken and 64 in the
  backpack: A-46 fixed, `ADV-QUIRK-48`); the docs did not say what the window shows then. Options: (a) Trade enabled by the price alone as the
  original's; the engine's refusal leaves the window as it was (nothing paid, the entry still
  offered, the picks kept), told in play's report only; (b) Trade disabled for such an entry (the
  client tests the hero's room from the view, or the view tells it per entry): a drawing the
  original never shows; (c) as (a), with a box telling why (a text the original has none of for
  this window: the client's own words). **Recommended (a)** and chosen, as built: nothing invented,
  the case rare (19 positions and 64 places full). Blocks nothing.
- **Built** (E24 M6 T6d3a, *provisional* where the agent chose): **`h3_ui::market`** (common,
  additive): `Screen::Buy` (2; `buttons` 16, 17 and 19), the ids `ARTIFACT` (8) and `ARTIFACTS`
  (56), `Market::stock` (the artifacts' numbers by entry, none sold) and `prices` (by entry and
  resource), `Texts::stock_title`, `purchases` and `artifacts`, the layout's
  `artifacts_background`, `artifacts` and `to_sale` (`[market]`), `layout` of screen 2 (no Max, no
  bar), `Open::stock` (the stock after a purchase), `Open::right_press` (the entry whose box a
  right press holds), `Answer::Buy`; a resource without a price of an entry the original's zero
  branch (the label "1/0", the amount 1: the engine refuses, `NoPrice`; *provisional*, never at a
  Black Market). **`h3_map_view::market`**: the keys `map.market.title.black` (GENRLTXT 350),
  `.title.merchants` (BLDGSPEC 22), `.purchase` (GENRLTXT 268), `.buy-hint.*` (Help.txt 610 to
  614); `stock`, `of` with the stock, its prices, screen 2's title by the place and the texts,
  `screen(MarketScreen::Buy)`; `Held` (a right press's: `Creature` or `Artifact`),
  `Open::right_press` giving it, `Open::refused` (MCL-Q227 (a): the view as it is, the picks
  kept), `after` giving the window the stock the view tells. The artifacts by their handles (the
  base pack's are the original's numbers, as the hero screen's). `h3-map-view market` (the
  harness's ours: the `stock` line as it opens, an entry's right press the artifact's box laid out
  as the hero screen's, `crate::hero::told_box`, the `artifacts` line at a Black Market's close);
  `h3map.py market` (the stock written into the original's record, the artifacts compared:
  `market_stock`, `market_artifacts`).
- **In play** (`MCL-STUB-7` narrowed): a Black Market's `Decision::Market` (screens `[Buy]`:
  `drawn`) is hosted over the map as the Trading Post's and the guild's (`Notice::Trade`,
  `crate::market_play`): Trade the session's `MarketAnswer::Buy` (the window given the view after
  it: the stock with the entry sold, the treasury, the picks cleared; a refusal `Open::refused`, the
  picks kept), an entry's right press its artifact's box held (`market_play::Market::hold_artifact`:
  `h3_map_view::hero::artifact_box` laid out by `crate::hero::told_box`; its `Fixed` gains the map's
  art), OK, Enter and Escape its `Leave`. **`Notice::Market` narrowed, not retired** (the agent's
  call): no map market reaches it now (a Trading Post's, a Freelancer's Guild's and a Black Market's
  are `Notice::Trade`); it stays the fallback for a market whose window play does not draw, a
  town's with its artifacts' sale (screen 3) until T6d3b, which play reaches only from the town
  screen (M7's), its key and notice kept so no fallback is lost.
- **Left:** screen 3 (T6d3b: a town's artifacts sold, read and recorded for M7), the town's
  Marketplace, Artifact Merchants and Freelancer's Guild on the town screen (M7's T6e,
  `QUEUE-ARCHIVE.md`'s inbox), a purchase's combination question (`MCL-STUB-111`), the turn's time's
  close.

## 6.40 A town's artifact sale, the market window's screen 3 (M6 T6d3b, read 2026-12-21)

T6d3's second piece (taken whole by the user: read, drawn, laid out from the engine's view and
recorded exact from a town, for M7's town screen to host; not in play on the map: no map object
reaches screen 3). Read whole: `market_sell_artifact_create` 0x5E5730 (E09 T52 had its items in
part), `market_sell_artifact_redraw` 0x5EBE80, `market_sell_artifact_slot` 0x5EA5D0,
`market_sell_artifact_proc` 0x5EDF60 (its three jump tables: the press 0x5EE67C, the click
0x5EE5EC, the right press 0x5EE5C0) again, its hint `market_sell_artifact_hint` 0x5EE6C0 (new),
the hints' group of `help_text_load` (`market_sell_artifact_hints` 0x6A6C50: Help.txt 617 to 621,
new), `market_window_run`'s case 3 (as the others': the offset, the picks, the amount and the flag
cleared, the redraw with 0). **The engine agrees with every rule the window shows** (TWN-MKT-005):
the view's `MarketWindow::artifact_sales` lists each place that sells (the worn positions by the
engine's position, then the backpack's indices) with its artifact and its price per resource, the
original's max(1, round(f32(f32(cost × A) / v))) at the trader's count; the war machines, the
Catapult and the Spell Book are not listed (`NotTradable`: the original's GENRLTXT 22); a sale
names its place (`MarketAnswer::SellArtifact { place, take }`), one artifact, the price gained. No
engine change, no question (MCL-Q229 not needed), no stub.

- **The window** (screen 3, at (100, 3), 601 × 593 with a shadow, as §6.37's): items in the
  executable's order: 0 `TPMrkAsS.pcx`; 1 the title (0, 15, 601, 30) `bigfont.fnt` colour 7
  centred; 2 the trader's words (319, 50), 250 × 77, centred both ways; **11 the resource wanted
  (429, 480)**; **9 the artifact offered `artifact.def` 44 × 44 (135, 469)**; 4 (124, 519) and 12
  (411, 520), 66 × 20; **14 (28, 48)** and 15 (317, 139) the headers, 257 × 20; 5 Trade
  `TPMrkB.def` (268, 520); **16 `TPMrkBu5.def` (515, 471), 17 `TPMrkBu1.def` (18, 521), 18
  `TPMrkBu2.def` (18, 471)** (to screens 0, 1 and 2); the right panel as screen 0's (42 to 48, 77
  to 83, 63 to 69); **84 to 106 the places' artifacts** `artifact.def` 44 × 44 (the 18 worn
  positions 0 to 17 as `docs/exe/map.toml` lists them, the backpack's five at x 42 to 226 step
  46, y 411); **130 `hsbtns3.def` (18, 410) and 131 `hsbtns5.def` (271, 410), 22 × 46, their
  hotkeys Left (0x4B) and Right (0x4D)**; **107 to 129 the places' frames `TPMrkSe3.pcx` 48 × 48**,
  2 left of and above each artifact; 146 `StatBar.pcx`, 147 the status line; OK 0x7802
  `iOk6432.def` (515, 520) with Enter and Escape. **No Max, no bar, no left panel** (no treasury
  shows).
- **The places** (`market_sell_artifact_slot` per place, the redraw's first pass): 0 to 17 the
  hero's worn positions 0 to 17 (the original's order; **SoD's fifth misc position, 18, is never
  shown**: MCL-Q228 (a), `TWN-QUIRK-20`'s sale reached after a move in the hero screen, as the
  original's); 18 to 22 the backpack: its first five with fewer than six artifacts, else from
  `market_backpack_offset` on, wrapping (modulo the count). A place with an artifact its picture
  shown at the artifact's frame and its frame taking the mouse; an empty one (a combination's
  locked part too: the original's hero holds none there) neither; the frame shown around the
  given place alone.
- **The redraw** (each pick, Trade, an arrow; at the opening without the show): item 2 **GENRLTXT
  269 with a pair** ("I can offer you %d %s of %s for your %s.": `market_rate`, GENRLTXT 161 above
  1 and 162 else, the resource's name, the artifact's name), else 163 after a trade, 164 before;
  **1 BLDGSPEC's row 22 (the Artifact Merchants) whatever the kind**; **14 GENRLTXT 272 with the
  hero's name**; 15 GENRLTXT 169. **A pair** (a place and a resource): Trade, 4, 11, 12 and 9
  shown and enabled (one artifact a trade: no amount test), 9 the artifact, 4 "1" (`market_amount`
  per unit), 11 the resource, 12 the price (`market_amount` × `market_rate`); **no pair:** Trade
  disabled, the others hidden. **The arrows disabled below six** (only disabled: never enabled
  again, the backpack only shrinks on screen 3). The right panel: each resource shown, its label
  **the given place's price in it as "%d"** (`decimal_format`; not screen 0's "1/%d"), empty
  without a given place; its frame around the wanted. The buttons 16 to 18 never tested.
- **The picks** (0x200/0xC: at the press, no sample): a place's frame (positions 0 to 12 and the
  backpack's) the given, a resource's (63 to 69) the wanted; the same again nothing. With both
  the rate the place's price, `market_per_unit`, `market_most` and `market_amount` 1. **Positions
  13 to 17** (the Ballista, the Ammo Cart, the First Aid Tent, the Catapult, the Spell Book; with
  an artifact, the frame taking the press) **show GENRLTXT 22 in an OK box** (`message_box` style
  1, centred, at the press: nothing picked).
- **Trade** (0x200/0xD on 5) with an amount: the resource plus the rate to the current player,
  the artifact removed (`hero_remove_artifact` or `hero_remove_backpack_artifact` at (offset +
  place − 18) mod count), the trade's flag set, both picks cleared, **the offset kept**.
- **The arrows** (130 back, 131 on, only above five): the offset moved by one, wrapping; the pair
  kept, its rate recomputed (below), the window again.
- **T-20 built as `TWN-QUIRK-18`'s ruling:** the original's every rate (the pick 0x5EE4C0,
  the arrows' recomputation, the labels 0x5EC3F5) reads backpack place p − 18 **without** the
  offset, while the offer's artifact, the hint, the right press and the removal take (offset + p
  − 18) mod count, and the drawing adds the offset only with six or more. **In the client's
  profile (`Bugs::Fixed`, play) the place shown is priced, named and sold** (the engine's price of
  the engine's place); **in the original's (`Bugs::Original`, the comparisons) the labels, the
  rate and item 12 are place p − 18's** and the offer, the hint, the right press and Trade name
  (offset + p − 18) mod count, as the executable's (`h3_ui::market::Market::bugs`). The engine
  pays the place's own price either way: a closing comparison after a scroll's sale differs by
  design (not recorded).
- **The screens' buttons** (16, 17, 18): the picks and the flag cleared, the dialog ended with
  screen 0, 1 or 2 (§6.37's); the offset 0 again at the next opening of screen 3.
- **The hover** (type 4 on entering another item than the dialog's +0x60, never set; 0x5EE6C0):
  Trade's, 16's, 17's, 18's and OK's hints (**Help.txt 617 to 621**: "Trade", "Trade resources",
  "Give resources to another player", "Buy artifacts", "Exit"), a resource's frame its name, **a
  place's frame its artifact's name** (the backpack's at (offset + p − 18) mod count; the war
  machines and the book named too); **the arrows none**, any other item and off the window none;
  the line drawn and shown at once.
- **The right button:** 0x200/0xE on a place's frame **but the book's (position 17)**
  `artifact_box` with the artifact (the backpack's with the offset; a scroll's spell) and the
  right button's flag: its description in a box of style 4 at y 28, held while the button is
  (§6.39's); the war machines' too; any other item nothing.
- **Keys:** OK's Enter and Escape; Left and Right the arrows' (a disabled arrow takes no key,
  0x4565E7); none else. GENRLTXT 22's box: its OK by the mouse or Enter.
- **The press sample** (`button_press`'s `button.wav`): Trade's, 16's, 17's, 18's, the arrows'
  (by the mouse or the key) and OK's as each goes down; none for a disabled one, a pick or a right
  press; the OK box's OK its own.
- **Sounds:** `button.wav` at each DEF button's down (`button_press` 0x4568B8: Trade, 16, 17, 18,
  130, 131, OK; none for a disabled one), the ledger's row built (`h3_ui::press` through
  `h3_ui::market::Open::sounds` and `h3_map_view::market::Open::sounds`, the OK box's after the
  window's); the screen's procedure, redraw, slot and hint play nothing, nor `artifact_box`'s held
  box nor `message_box` itself (`scripts/exe.py sounds`: no site there).
- **Seen** (the recordings): every reading above as read; **every recording exact at its first
  run** (nothing to fix): the 18 worn positions and the backpack's five at their places (SoD's
  fifth misc position's artifact never drawn), the labels "%d" of the given place's price in each
  resource, the offers in gold and in wood ("units" and "unit"), GENRLTXT 22's box centred over the
  window at the Ballista's and the book's press (the window's status line keeping the place's
  name under it) and closed by Enter, the arrows by the mouse and the keys, **T-20 as read**
  (after the right arrow the place showing the Badge of Courage labelled and offered at Titan's
  Gladius's price; Trade removing the Badge; a pair kept through the arrow at the unscrolled
  place's price), **its tail** (two sales from the first place after the arrow leave five with the
  offset 1: the drawing the backpack's first five, the arrows disabled, the first place's hint the
  Shield of the Dwarven Lords: (offset + p − 18) mod 5's), the held boxes of the Helm, the Skull
  Helmet and the Ballista, the book's right press nothing, screens 0 and 1 at the town by the
  buttons 16 and 17 (the Marketplace's title, the treasury, the buttons 17 and 18 at a Dungeon with
  its merchants and a visitor), the closing ones' treasury and the hero's artifacts after.
- **Recorded** (`h3map.py market`, `clients/map/market/`, each twice, every box exact, 0 pixels
  differing): one situation, `market-merchants` (Red's Dungeon at (20, 20) with a Fort, its
  Marketplace and its Artifact Merchants; Red's Knight on its entrance, the visitor, wearing nine
  artifacts with the Ballista, the Catapult, the Spell Book and the Cards of Prophecy in SoD's
  fifth misc position, carrying seven from Titan's Gladius). Forty-seven recordings: `sale-open`;
  the hovers `sale-hover-worn`, `-backpack`, `-machine`, `-book`, `-take`, `-trade`,
  `-resources`, `-transfer`, `-artifacts`, `-ok`, `-arrow`, `-empty`; the picks `sale-given`,
  `-given-backpack`, `-wanted`, `-pair`, `-pair-wood`, `-pair-backpack`, `-pair-again`; the box
  `sale-machine`, `sale-book`, `sale-machine-closed`; Trade `sale-trade-worn`, `-trade-backpack`;
  the arrows `sale-scroll-right`, `-scroll-left`, `sale-key-right`, `-key-left`; T-20
  `sale-scrolled-given`, `-scrolled-pair`, `-scrolled-trade`, `sale-pair-scrolled`,
  `sale-below-six`; the right presses `sale-rpress-worn`, `-backpack`, `-machine`, `-book`; the
  presses `sale-press-trade`, `-press-disabled`; the screens `sale-to-resources`, `-to-transfer`;
  five closing ones compared by Red's treasury after, each colour's change and the hero's
  artifacts after: `sale-leave-ok`, `-leave-enter`, `-leave-escape`, `sale-sold-closed` (the Helm
  for gold), `sale-backpack-closed` (the Badge for gold, the Centaur's Axe for wood).
- **Not recorded:** a town's screen 2 (the Artifact Merchants' seven are the original's own draw,
  `market_buy_artifact_create`'s; T6d3a recorded screen 2 at a Black Market) and a Conflux (its
  Marketplace's screen 0 has no button 18 in the original, E09 T52 §2.2: the faction test lacks 8;
  the engine's screens offer the purchase, ours' button shows: M7's to settle on the town screen);
  **a sale after a scroll closed and compared by the treasury** (T-20: the original pays place p
  − 18's price, the engine the place's own: the window after it is recorded open); a Spell
  Scroll's right press (its spell's picture; the situations give no scroll a spell); Escape on
  GENRLTXT 22's box (the hero
  screen's boxes take Enter alone in the client's model); a press and a release apart over two
  items; the turn's time expiring with the window open; an ally's town (the merchants open for
  the current player's visitor at its own count, E09 T52 §2.1).
- **Built** (E24 M6 T6d3b, *provisional* where the agent chose): **`h3_ui::market`** (common,
  additive): `Screen::SellArtifact` (3; `buttons` 16, 17 and 18), `Place`, the ids `SOLD` (9),
  `SALE_PICTURES` (84), `SALE_FRAMES` (107), `BACKPACK_LEFT` (130), `BACKPACK_RIGHT` (131) and
  `WORN`, `SALE_PLACES`, `UNTRADABLE`; `Market::worn`, `backpack`, `sale_prices` (by (artifact,
  resource): a price is the artifact's, whatever its place) and `bugs`; `Texts::merchants`,
  `hero_artifacts`, `sale_offers` (by (artifact, resource, price): T-20's offer names one artifact
  at another's price), `artifact_names`, `untradable`; the layout's `sale_background`,
  `sale_frame`, `backpack_left`, `backpack_right` (`[market]`); `layout` of screen 3,
  `Open::place` (what a position names), `artifact`, `offset`, `artifacts` (the hero's after a
  sale), `arrow_key`, `texts`, `Answer::SellArtifact`, `Answer::Untradable`. **`h3_map_view::
  market`**: the keys `map.market.sale-offer` (GENRLTXT 269), `.hero-artifacts` (272),
  `.untradable` (22), `.sell-hint.*` (Help.txt 617 to 621); `Sale` (the engine's worn positions
  by the original's, `h3_map_view::hero::engine_worn` of the hero screen's layout, and the
  profile) in `of` and `open`; `screen(MarketScreen::SellArtifact)` built (every screen now);
  `Answer::Told` and `Open::tell` (the OK box over the window, modal); `Held::Artifact { artifact,
  spell }`; `after` giving the hero's artifacts; the keys Left and Right. `Notice::Market` reaches
  no window the engine opens (`MCL-STUB-7` narrowed, kept for M7's hosting); `crate::market_play`
  hosts screen 3 (its sources from the session's rules, the OK box through `crate::hero::told_box`,
  the keys, the new assets decoded). The harness's `h3-map-view market --town` (the engine's
  `TownCommand::Market`, screen 3 through screens 0 and 2) and `h3map.py market`'s town entries
  (`market_town_open`, `told`, the keys, the places' spots).
- **Left:** M7's T6e (the town's Marketplace, Artifact Merchants and Freelancer's Guild hosted on
  the town screen: `QUEUE-ARCHIVE.md`'s inbox), a purchase's combination question (`MCL-STUB-111`),
  the turn's time's close.

## 6.41 The Hill Fort's window (M6 T6e, read 2026-12-21)

T6's fifth window, the map's alone (no town shares it). E08 T127a2 read its rules (the rows, the
prices, the clicks: `E08-trades.md` §13); this task the rest, whole: `hill_fort_dialog_create`
0x4E75F0 (its items), `hill_fort_rows` 0x4E7EB0's messages to them, `hill_fort_dialog_proc`
0x4E8850 (the moves, the presses), `hill_fort_item_press` 0x4E8690 (new), `hill_fort_dialog_destroy`
0x4E7E10 and the map's call (`visit_object`'s case 35, 0x4A9172 to 0x4A91DD). The engine agrees
with every rule (E08 T130, D-74); its view (`HillFortWindow`: each stack's row with its upgrade,
price and state, the whole's price and state) gives every fact the window shows.

- **The window** (flags 2: no shadow): 652 × 348, built at (50, 50), centred by `dialog_place`
  (−1, −1) before it shows: **(74, 126)**; the arrow cursor set and shown first (`mouse_set_cursor`
  0, 1). Its items in order:
  - 200 `APhlftBk.pcx` (0, 0) whole, **in its own colours**: the viewing player's (0x200/0xD to id
    200) go to the newer item 200, OK's box, which has none (MCL-Q231; recorded: blue for Red);
    202 the object's name (OBJNAMES 35, "Hill Fort") (0, 20, 652, 348) in `bigfont.fnt` colour 7;
    203 the hero's large portrait (30, 60), 58 × 64; **201 the status line** on `APhlftrt.pcx` (7,
    322, 637, 19) in `smalfont.fnt` colour 1; 200 again, `Box64x30.pcx` (293, 274); **0x7802 OK**
    `iOkay.def` (294, 275), 64 × 30, **Escape and Enter**.
  - For each slot i, x = 104 + 76i: 205 + i the creature's portrait `TwCrPort.def` frame creature +
    2 at (x + 3, 60), 58 × 64; 212 + i the count in `Verd10B.fnt` colour 1, right, in a box 58 × 64
    at (x + 3, **107**: 124 less the height of `Calli10R.fnt`, 17, not its own font's 18), so its
    box reaches from the portrait's foot to beside the button; 219 + i `smalres.def` frame 6 (gold)
    at (x, 128) and 226 + i its text in the same box 62 × 18, `smalfont.fnt`, right; 233 + i and
    240 + i a second resource's, 20 below.
  - For each resource r, at (104 + 76r, 237), 62 × 20: 247 + r `smalres.def` frame r, 254 + r its
    amount in the sum, right.
  - 261 + i the slot's button (x + 3, 171), 58 × 29, **the keys 1 to 7**; **204 All** (30, 232),
    58 × 29, **A**.
- **A stack's row:** its portrait, its count (`%d`), the gold's picture whatever the price with the
  text of the price (`%d`), GENRLTXT **345 "Free"** (level 1) or **346 "N/A"** (no upgrade); the
  second resource the **last** of the other six the price has, its picture and amount; its button's
  DEF by the state (`hill_fort_row_buttons` 0x63EB34: `aphlf1y.def`, `aphlf1g.def`, `aphlf1r.def`
  for 0, 1, 2), enabled in every state. **An empty slot:** its portrait, count and pictures hidden,
  its button disabled (frame 2) in the constructor's DEF, the third. **The sum:** each resource's
  amount above 0 with its picture, neither at 0; All's DEF by the whole's state
  (`hill_fort_all_buttons` 0x63EB40: `aphlf4y.def`, `aphlf4g.def`, `aphlf4r.def`).
- **The second amount left behind** (0x4E81BC; **MCL-Q229**): a row without a second resource hides
  the picture 233 + i and leaves the text 240 + i as it was, so an upgraded Angel's row reads "N/A"
  with "2" under it (recorded: `upgrade-second`, `all`).
- **A click** (0x200/0xD): a slot's by its state: 1 the stack upgraded and paid, 0 GENRLTXT **314**
  ("already upgraded", a neutral creature's too), 2 **315**, each in a box of style 1 (an OK, no
  picture, centred); All's by the whole's: 1 every row in slot order without a message, 0 **316**,
  2 **317**; after either, a box's too, the rows computed again and the window drawn whole and
  shown. OK ends the dialog; the visit then sets the team's kind mark. A box's OK takes Enter alone
  (its one hotkey; recorded: `told-none-escape`).
- **The hover** (the procedure's type 4; `dialog_item_id_at`: the newest item shown and not
  disabled): on another item than the last (`hill_fort_hovered` 0x67F184) the default cursor's
  frame 1 and its text into 201, drawn and shown: 203 GENRLTXT **16** with the hero's name and its
  class, 204 **433** "Upgrade All Creatures", 205 + i the creature's plural, 261 + i **319** with
  it; any other item, and none (off the window), the frame 0 and the empty text. So a portrait's
  foot (from 47 below its top, the count's box) names nothing, and an empty slot's button is the
  title's box. The text is not written again while the mouse stays on an item (an upgraded
  stack's button keeps its creature's old name). **The item outlives the dialog** (**MCL-Q230**):
  the global is −1 at the program's start alone, so the next window's first move onto the item the
  last one was left on (by a key's close) names nothing.
- **A press of either button** (0x200/0xC, 0xE at the press; `hill_fort_item_press` 0x4E8690): 203
  the hover's text in `message_box`, the left's an OK box, the right's a popup held (style 4); a
  creature's portrait or its count's box **the creature's own dialog** (`creature_type_dialog_create`
  0x5F4210 centred, (251, 144), 298 × 311), the left's modal with its OK, the right's held; nothing
  on an empty slot and any other item (a price, the sum, a button's right press).
- **Sounds:** `button.wav` at each DEF button's down (`button_press` 0x4568B8, the ledger's row:
  the slots', All's, OK's, a box's and the creature dialog's OK; none for an empty slot's); the
  window's functions play none (`scripts/exe.py sounds`: no site from 0x4E75F0 to 0x4E8BB8), an
  upgrade neither.
- **Seen** (the recordings): every reading above as read, **every recording exact at its first
  run**: the background blue for Red, the empty slot's button grey in the third DEF's frame 2, the
  counts at y 107, the stale "2" and the Angels' "8", the button whose gems the first upgrade
  spent turned red (`upgrade-dear`), the message box's cursor put back, the creature's dialog
  centred.
- **Recorded** (`h3map.py hill-fort`, the runbook's "The Hill Fort"; `clients/map/hill-fort/`, each
  twice, every box and every row's state exact, 0 pixels differing): three situations, Red's Ranger
  below a Hill Fort at Normal's start: `fort-mixed` (Pikemen × 20 free, Archers × 10 for 125 gold,
  Wood Elves × 3 for 37, Pegasi × 3 for 56, an Angel for 2 000 gold and 2 gems, Rogues × 5 without
  an upgrade, a slot empty), `fort-dear` (Angels × 4 and Giants × 3, each affordable alone, not
  both; Pegasi × 3 000 for 56 250; Marksmen) and `fort-none`. Thirty-nine recordings: `open`,
  `open-dear`, `open-none`; the hovers `hover-hero`, `-all`, `-creature`, `-count`, `-row`,
  `-empty`, `-off`; the presses `hero-box`, `hero-popup`, `creature`, `creature-closed`,
  `creature-held`, `creature-count`, `rpress-gold`, `press-row`, `press-all`, `press-empty`; the
  refusals `told-none`, `-none-closed`, `-none-escape`, `-dear`, `-all-none`, `-all-dear`; the
  upgrades `upgrade-free`, `-second`, `-key`, `-hover`, `-dear`, `-dear-told`, `all`; six closing
  ones compared by the hero's army and Red's treasury after: `leave-ok`, `-enter`, `-escape`,
  `upgrade-closed`, `all-closed`, `dear-closed`.
- **Not recorded:** the last window's item kept over two visits (MCL-Q230), two other resources in
  one price (no town creature's upgrade has them: the last alone would show), another player's
  colours, a press and a release apart over two items, the turn's time expiring with the window
  open, a game of version 0 (`E08-trades.md` §21).
- **Built** (E24 M6 T6e, *provisional*, the agent's choices): **`h3_ui::hill_fort`** (common,
  additive): `HillFortLayout` (the layout's `[hill_fort]`), `Standing`, `Price`, `Row`, `HillFort`,
  `Texts` (the host's facts and texts), `layout` (the items in the executable's order, OK's box a
  distinct id), `Open` (`hover`, `cursor`, `hovered` the item kept for the next window, `press`,
  `moved`, `release`, `right_press`, `right_release`, `key` by the scan code, `key_up`, `let_go`,
  `again` the rows after an upgrade; `Answer::Told`, `Popup`, `Creature`, `Upgrade`, `All`,
  `Leave`), `PLACE`, `SIZE`. **`h3_map_view::hill_fort`**: the keys `map.hill-fort.*` (GENRLTXT 314
  to 317, 319, 345, 346, 433; the title `object.35`, the hero's text the hero screen's), `of` (the
  engine's rows by slot, "Free" an upgrade without a price, the second resource the price's last),
  `open`, `Kit`, `child` (a box, a popup, the creature's dialog by `creature::open_type` at
  `CREATURE_AT`), `Open` (its child, the engine's commands, `after`). `h3-map-view hill-fort` (the
  harness's ours, `Bugs::Original`); `h3hillfort.py` (`h3map.py hill-fort`). `h3_sdl::Key`'s `Digit3` to `Digit7`
  (common, additive).
- **In play** (`MCL-STUB-7` narrowed): the engine's `Decision::HillFort` is hosted over the map in
  place of its notice (`HostedWindow::HillFort`, `crate::hill_fort_play`, `paint::hosts_window`): a
  slot's button and All the session's `HillFortAnswer::Upgrade` and `All`, the window given the
  view after each (the rows, the sum, the states), OK, Enter and Escape its `Leave`; the default
  cursor's frame 1 over an item with a text (`Dialog::cursor_frame`). **The original's three
  oddities are not play's** (the user, 2026-12-22, each (b); `hill_fort_play::ODDITIES`,
  `Bugs::Fixed`): the second amount goes with its picture (MCL-Q229), each window starts with no
  item entered (MCL-Q230), the background takes the viewing player's colours (MCL-Q231: its
  palette's entries 224 to 255 are the 32 player colours of the other windows' backgrounds,
  `TPMrkAbS.pcx`'s byte for byte, and 8.5 % of its pixels use them).
- **Left:** nothing of the Hill Fort (the shared pass and its creature dialog's step: §6.56).

## 6.43 The Altar of Sacrifice's window: the frame and the artifacts' screen (M6 T6f, read 2026-12-21)

The largest window of T6 (the user's order: read, drawn, recorded, in play in one piece, in three
parts: this section, §6.44 the creatures, §6.45 the sacrifices with their level-ups and play).
E08 T127a2 had read its rules (GAM-DEC-012, HER-ALT); read whole here: every function from
0x55FC30 to 0x5654C0 (`docs/exe/map.toml`: 22 new entries, 13 more told in full), the visit's case
`visit_altar_case` 0x4A8541 and the hints' group (`altar_help_texts` 0x6A6638: Help.txt 568 to
587). **The engine agrees with every rule the window shows**: the view's `Decision::Altar`
(`AltarWindow`: the hero, whether it sacrifices artifacts and creatures, each artifact's experience
by its place, each stack's per creature, the experience lacking for the next level) and the hero
model's `gained_experience` (Learning over an amount) give every fact. No engine change.

- **The window** (`altar_dialog_create` 0x55FDD0, 600 × 593 with a shadow): built at (100, 2), then
  **centred by the visit** (`dialog_place` with −1, −1: (100, 3)); one dialog, **both screens'
  items built at once** and one's hidden while the other shows (0x200/6 with 6: neither drawn nor
  taking the mouse). The items in the executable's order (`h3_map_view::altar::layout`): the
  artifacts' screen's (100 to 196), the creatures' (197 to 251), then the common ones: GENRLTXT 476
  (24, 414), 104 × 50 and the experience lacking (44, 468); 477 (24, 492), 104 × 42 and the total
  (41, 536), 66 × 16 `smalfont.fnt`; **Sacrifice `AltSacr.def` (269, 520), 64 × 32; Done
  `iOkay.def` (515, 520), 64 × 30 with Enter alone**; the status line (8, 567), 584 × 18. The
  backgrounds in the viewing player's colours.
- **Which screen first:** the artifacts' when the hero's class's faction sacrifices them (the
  record's alignment: good and neutral), else the creatures' (evil and neutral); each screen's
  button to the other is enabled by the other's flag (a neutral hero's both).
- **The artifacts' screen** (`altar_artifacts_create` 0x560380, `altar_show_artifacts` 0x562A20):
  `AltrArt2.pcx` since SoD, `AltarArt.pcx` before (18 positions); the hero's **19 worn positions**
  `artifact.def` 44 × 44 at 0x641228's places, each over a layer of the same place; the backpack's
  first **five** (43, 352), 44 apart, with `hsbtns3.def` (20, 352) and `hsbtns5.def` (264, 352),
  22 × 46; the altar's **22 places** at (314, 50), five a row (four rows 70 apart, two at (395,
  330)), 54 apart, each with its experience below (48 × 16 at (x − 2, y + 47)); **the artifact on
  the cursor in its own place** (279, 440) with its experience (269, 492), 66 × 16; `AltEmBk.def`
  (146, 520), `AltFill.def` (392, 520), `AltSacC.def` (515, 421), 64 × 32; GENRLTXT 478 (317, 23)
  and 479 (159, 415), colour 7.
- **A left press moves at the press** (the items' +0x34, no sample). *A worn position*
  (`altar_worn_click` 0x5632A0): with nothing held, **the Spell Book opens the book**
  (`spell_book_dialog` with the kind 2), **the Catapult tells GENRLTXT 483** in an OK box, another
  goes onto the cursor; with one held, the position takes it when `hero_can_replace_artifact` says
  so (its own artifact onto the cursor in turn), else nothing. *A backpack's place*
  (`altar_backpack_click` 0x5636C0): its artifact onto the cursor, the rest moved up; with one held
  it goes in **at the place pressed** (past the end: the end), or its refusal in an OK box, still
  held (**GENRLTXT 153** with the backpack full, **154** for a war machine). *An altar's place*
  (`altar_place_click` 0x563A80): exchanged with the cursor. The artifact held is the cursor
  (`mouse_set_cursor` with 4) and **the positions that take it are lit** (`artifact.def` frame 144
  over what they show).
- **The buttons** (at the release over them): the arrows turn **the hero's own backpack** (the last
  first, the first last), enabled above five; the backpack onto the altar's free places in order;
  **every artifact: the worn positions 0 to 15, then the backpack**, until the 22 are full (the
  Catapult 16, the book 17 **and SoD's fifth misc position 18 left**, as A-47's reading; the war
  machines go, worth 0); the creatures' screen.
- **The two buttons' enabling is the backpack's alone** (0x562C26: `hero_worn_count` 0x4D9070 asked
  with 1 counts nothing): a hero that wears artifacts and carries none cannot lay them all at once
  (recorded: `worn-only`; **MCL-Q236**). Tested only as the screen shows, never after a move. In
  the client's profile the button is enabled with anything it lays, worn or carried, and both are
  tested after each move (answered (b), 2026-12-22).
- **The total** (`altar_update` 0x562500): what the altar's places and the cursor hold, each with
  the hero's Learning already in it, with a comma every three digits; **Sacrifice enabled while it
  is above 0** (a Ballista alone: disabled); the experience lacking for the next level.
- **Leaving gives back:** Done and the creatures' button put every artifact taken back: the worn
  ones where they were taken off when the hero takes them there, else another position that takes
  them, else the backpack's end; a carried one the backpack's end (`altar_done` 0x564A80,
  `altar_to_creatures` 0x564910). **What was moved elsewhere stays**:
  Titan's Gladius taken from the backpack and worn is worn after Done, the backpack stays turned
  (recorded: `done-moved`; play puts one still on the cursor back at the place it was picked up from
  first since T9, §6.57). **The creatures' button leaves the cursor as it is**: an artifact held
  is given back but its picture stays under the mouse until one is next moved (recorded:
  `screens-held`; MCL-Q239: the arrow in the client's profile). The client's window holds the hero's artifacts itself
  (`altar::stage::Stage`) and sends the moves after the leave (§6.45).
- **Keys:** Enter Done's; **Escape nothing** (recorded: `escape`; MCL-Q237: in the client's profile
  Done's too). None else.
- **The hover** (`altar_dialog_hint` 0x5653F0, the items' own type 4): on entering another item its
  hint, the window drawn whole; off every item the line kept; a disabled button passes the mouse to
  what is under it. A worn artifact's, a carried one's and an altar's place's its name, an empty
  position's ArtSlots.txt's, an empty altar's place's and the cursor's Help.txt 582, an
  experience's 583; the buttons' 568, 570, 571, 572, Sacrifice's **584** here (585 on the
  creatures' screen); the arrows none.
- **The right button** (while nothing is held on the cursor): an artifact's box (`artifact_box`
  0x4D9A00, the book's and the Catapult's too); the buttons' helps (the disabled ones' too; the
  arrows' 586, 587); any other item its hint in a box if it has one (`dialog_right_click`
  0x5FF790: the cursor's place, an experience under an artifact); an empty place, an empty
  position and the background nothing.
- **Built** (*provisional* where the agent chose): `h3_map_view::altar` (`layout`, `of`, `open`,
  `Open`, `Answer`, `Opening`) and `altar::stage`; the layout's `[altar]`; the keys `map.altar.*`
  and the family `artifact-slot` (ArtSlots.txt); the viewer's `h3-map-view altar` and what shows
  over it (`h3_map_client::altar::Laying`); the harness's `h3map.py altar` (`h3altar.py`) with the
  runbook's "The Altar of Sacrifice". The Spell Book's press opens the hero's
  book since T9 (§6.64).
- **Sounds:** `button.wav` at each button's down (`button_press` 0x4568B8), the OK boxes' their
  own; none for a press on a picture, at the opening or the close.

## 6.44 The Altar of Sacrifice's creatures' screen (M6 T6f, read 2026-12-21)

Read whole with §6.43 (`altar_creatures_create` 0x5610F0, `altar_slot_row_create` 0x561F70,
`altar_show_creatures` 0x563150, `altar_slot_show` 0x562DA0, `altar_select_creature_slot` 0x564FE0,
the bar's `altar_slider_moved` 0x565380, the three buttons).

- **The items** (197 to 251, over the same dialog): `AltarMon.pcx`; GENRLTXT 273 with the hero's
  name (28, 21), 256 × 18; the slot selected's label (29, 56), 256 × 42 `medfont.fnt`; 480 (317,
  21), 481 (318, 56); the **seven slots on both sides** (3 × 2 from (45, 109) and (334, 109), 83 and
  98 apart, the seventh at (128, 305) and (417, 305)): the text below (66 × 16), the portrait
  `twcrport.def` 58 × 64 at the creature + 2, the selection its frame 1; the **large pictures**
  (149, 421) and (395, 421) with their texts (145, 493), (391, 493); the **bar** (230, 479), 138 ×
  16, not blue, no page, no keys; `IrcBtns.def` (146, 520), `AltArmy.def` (392, 520), `AltArt.def`
  (515, 421), 54 × 32.
- **Shown** (at the opening and by the button): every amount cleared, no slot selected, the bar and
  the most button disabled (**the bar keeps its ticks and value**: its thumb stays where it was,
  darkened; recorded: `screens`), every creature's button enabled above one creature in all.
- **A left press on a slot** (either side, at the press): another slot is **selected** (its frame on
  both sides, the label GENRLTXT 485 with the plural, the large pictures, the bar at its amount);
  **the slot selected, or a large picture, opens the creature type's dialog** centred and modal
  (`creature_type_dialog_create` 0x5F4210), the army's side while its stack is not whole on the
  altar, the altar's while some is.
- **The last stack's rule** (`altar_select_creature_slot` 0x5651DF, `altar_all_creatures`): the
  bar's most is the stack's count, **less one when every other slot is empty or given whole**; the
  army always keeps a creature. It is asked when a slot is selected, so a slot selected before the
  others were given whole keeps its old most until it is selected again.
- **Every creature** (from slot 6 down to 0, each whole but the last kept one), the bar at its last
  tick. **With a slot selected before it, the bar keeps the most it had** (the whole stack), so the
  most button, or the bar, **then gives the whole army**, and Sacrifice takes it: the hero stands
  with no army (recorded up to the total: `all-selected`; the engine refuses the sacrifice,
  `AltarError::LastCreature`: **MCL-Q235**; in the client's profile the bar is reset to the
  slot's own most).
- **The experience** of an amount (`altar_set_creature_amount` 0x564C00): trunc(L × f32(amount × 5
  × (AI value / 40))), the Learning truncated a stack; GENRLTXT 123 with it, commas; the total
  their sum, Sacrifice enabled above 0.
- **The bar:** its arrows one, a press in the track the amount at the mouse, an arrow held; its
  value the slot's amount at once, the total with it. The most button the bar's last tick.
- **The hover:** a slot's pictures GENRLTXT 482 with the plural (an empty one's none), its text 581
  on either side (an empty one's too), the large ones' 573 to 576, the bar 577 (**disabled too**: only the
  buttons pass the mouse on), the buttons 578, 579, 580, Sacrifice 585.
- **The right button:** any slot's creature type's dialog held (not only the one selected), by the
  same sides' rule; a large picture's the same, **with no slot selected GENRLTXT 484 held**; the
  buttons' helps, the counts', the large pictures' texts' and the bar's hints (**a text only while
  it is drawn**: an empty slot's count gives the mouse its hint but no box); an empty slot
  nothing.
- **Built:** `h3_map_view::altar::Open` (both screens one window), the bar `h3_ui::scrollbar`, the
  creature type's dialog `h3_map_view::creature::open_type` in the visit's place, centred.
- **Sounds:** as §6.43's; the bar's none.

## 6.45 The Altar's sacrifices, their level-ups over the window, and play (M6 T6f, 2026-12-21)

- **Sacrifice** (`altar_sacrifice` 0x5646A0, at the button's release): what the altar and the cursor
  hold destroyed, or each slot lowered by its amount; **the window drawn with the places empty and
  its old texts**; `hero_gain_experience` 0x4E33B0 with the total, **its level-ups over the window**
  one after the other (`hero_level_up` 0x4DAA20's dialog, §5's, at its own place, each with
  `nwherolv.82m`); then the total 0, the experience lacking written, the window drawn again: **it
  stays open**. Recorded: without a level (`sacrifice`, `sacrifice-creatures`), with one
  (`level-up`), with two and more (`level-up-two`, `level-up-creatures`), of the last stack but
  one creature (`last`).
- **The window closed:** Done gives everything back (§6.43) and leaves; the hero's new stats, army
  and experience on the map's panels.
- **The engine's** (GAM-DEC-012): `AltarAnswer::Artifacts { worn, backpack }` or `Creatures {
  amounts }`; an experience that brings a level with two offers **closes the Altar's decision
  until it is answered** (`LevelUpOpened`; `Answer::LevelUp`), then opens it again (`AltarOpened`);
  a level with one offer or none is given at once (`LevelGained`) and the Altar stays. The window
  shows both as the original's: each level's dialog in order, the engine asked at a two offers'
  OK, the texts written once the last closed.
- **What moved in the window** (§6.43: Titan's Gladius worn from the backpack stays worn): the
  engine's Altar moves nothing and refuses `Manage` while it is open, so **the client sends the
  moves after the leave** (`Manage::Artifact`, `altar::stage::Stage::moves`: the fewest that make
  the engine's hero the window's); a sacrifice names the engine's own places whatever the window
  shows (*provisional*; MCL-Q238: the turn's time expiring with the window open loses the moves,
  never an artifact).
- **Play** (`crate::altar_play::Hosted` over `crate::altar::Laying`, `HostedWindow::Altar`,
  `paint::hosts_window`): the Altar's decision asked at the visit in place of its notice
  (`Question::window`), hosted over the map until it closes; both screens' assets decoded before
  its first frame; the artifact held the cursor (`dialogs::Dialog::artifact`), none under a held
  box; the levels told by each answer's events (`town_play::levels::levels_of`) over the window
  and **not again on the map** (the visit's find laid out again without them); then the leave, the
  visitor's status and army as the engine's view holds them. `MCL-STUB-7` narrowed.
- **Sounds:** the buttons' `button.wav`; a level-up's `nwherolv` as its dialog shows, at once with
  each (`hero_level_up` 0x4DAA2B, the ledger's row built here too); the sacrifice itself plays
  none (`exe.py sounds`: no site in 0x55FC30 to 0x5654C0 but the buttons').
- **Seen** (the recordings): the window at (100, 3), centred by the visit (built at (100, 2)); the
  disabled bar's hint shown where a disabled button's is not; a count's, an experience's and the
  bar's right press their hints in a box; the cursor's picture kept over the switch of the
  screens; the modal creature type's dialog's creature stepping, the held one standing; the item
  pressed keeping its hint until another is entered; everything else as read.
- **Recorded** (`h3map.py altar`, `clients/map/altar/`, each twice, every box exact, 0 pixels
  differing, the window's facts, the hero's and the cursor equal): six situations
  (`altar-artifacts` a good hero's, `altar-creatures` an evil one's, `altar-both` a neutral one's,
  `altar-lone` one stack, `altar-full` more artifacts than places, `altar-worn` an empty
  backpack), **thirty-two recordings of 201 shots**. The artifacts' screen: `open`, `hovers`,
  `take`, `place`, `machine` (the Ballista, the Catapult, their boxes), `arrows`, `from-backpack`,
  `all`, `full`, `worn-only`, `rights`, `rights-held`, `presses`; the creatures': `creatures`,
  `creatures-hovers`, `bar`, `all-creatures`, `all-selected`, `last`, `creature-types`,
  `creatures-rights`; both: `screens`, `screens-held`; the sacrifices: `sacrifice`,
  `sacrifice-creatures` (no level), `level-up` (one level, both keys and the click, the Altar
  again, Done), `level-up-two` (two), `level-up-creatures` (one, of creatures); the closes, the
  hero compared after: `escape` (Enter), `done-taken`, `done-moved`, `sacrifice-closed` and the
  last shot of `sacrifice-creatures`, `screens-held` and the three level-ups.
- **Played** (`clients/map/games/altar.window.txt`, `--drawn-cursor`, on `altar-both`'s map): the
  Skull Helmet taken and worn, the Centaur's Axe sacrificed (the engine's `Artifacts`), level 2's
  dialog over the window (an offer by a click, the other by the key 1, Enter: `LevelUp`), the
  Altar again, an artifact's box held, the creatures' screen, a Wolf Rider by the bar, its type's
  dialog, Max, Sacrifice (`Creatures`), Titan's Gladius on the cursor and Done (`Leave`, then the
  two `Manage::Artifact`), the hero's status on the panel; the window again, everything laid by
  its button (then dead with the backpack's), the Helmet worn again (the button alive by it alone),
  Escape (Done's, everything given back); the window once more, Enter.
- **Not recorded:** *(the Spell Book opened at the Altar: recorded at T9, §6.64)* the 18 positions of a map
  before SoD (`AltarArt.pcx`; the harness' maps are SoD's), a Spell Scroll's box, a full backpack's
  refusal (GENRLTXT 153: the same box as 154's, `machine`), a thumb dragged, the turn's time
  expiring with the window open (`altar_time_expired` 0x565430: A-48), a level with one offer or
  none (§5's dialogs, recorded there).
- **Answered** by the user (2026-12-22): MCL-Q235 (a), MCL-Q238 (a) and MCL-Q239 (a) as built;
  MCL-Q236 (b) and MCL-Q237 (b), §6.43, in play's profile alone.
- **Left:** *(the book over the window: built at T9, §6.64; the shared pass: §6.56)*.

## 6.46 The view of the world (M6 T6g, read 2026-12-21)

*Read whole in the executable (`docs/exe/map.toml`, the entries at the addresses below), then
recorded; the engine's side is E12 T34's (E12-design §48).* The original's one window shows the map
small: V and the adventure options' first button open it plain, View Earth and View Air with what
they reveal.

- **The run** (`view_world_run` 0x5FBF90, the spell and the hero's mastery its arguments): six
  flags. **View Earth** (3): the resource piles; from Advanced the mines; at Expert the ground.
  **View Air** (5): the artifacts; from Advanced the heroes; at Expert the towns. Any other spell
  none. The lifted hero put back (`adventure_hero_stop`), the window built (0x5FA600), the part laid
  out around the adventure view's tile (9, 8), drawn, the dialog run modal. After it
  `minimap_redraw` with the cast's reveals goes into the back buffer and `adventure_full_update` (1,
  0) draws over it before anything is shown: **nothing revealed is ever seen after the close**
  (E12-design §48's "the minimap once after" shows nothing; recorded: `close-escape`). Then
  `adventure_spell` spends the cost and `status_window_choose` (1, 1, 1) runs.
- **The dialog** (0x5FA600, 800 × 600, no shadow; its procedure 0x5FCB10): `VWorld.pcx` at (607,
  195) over the panel; the minimap's area (item 20, 144 × 144 at (630, 26)); the title GENRLTXT 612;
  the legend, nineteen `VWsymbol.def` frames of the viewer's colour with GENRLTXT 613 to 626 in
  `Calli10R.fnt`; the zooms' buttons 16, 17, 18 (`VWMag1`, `VWMag2`, `VWMag4.def`; keys 1, 2, 4),
  the one in force selected; the puzzle map's 19 (`VWPuz.def`; P); the level's two in one place, 22
  (`iam010.def`, to the underground) and 23 (`iam003.def`, to the surface), in the viewer's colours,
  the one of the other level shown; OK (`iOkay32.def`; Enter, Escape). **No hint, no right press,
  no status text** (its items have none), no scrolling by the edge or the arrows; the town and hero
  lists, the date and the resources under it are the adventure screen's, as they stood. On a map of
  one level the button to the surface hides by a field nothing wrote yet (MCL-Q248).
- **The zooms** (0x68C6B8 the scale, 0x68C6BC the tile): x1 7.68 and 7 pixels a tile, x2 11.84 and
  11, at which it opens, x4 16.0 and 16. **The part** (`view_world_centre` 0x5FC240): min(608 / S,
  the side) columns and min(544 / S, the side) rows, centred in 608 × 544 (the rows 8 lower), the
  middle tile less half of them held inside the map, 0 along a side shown whole. A zoom keeps the
  middle tile, the level's button the corner; both show the whole screen.
- **The minimap's area** (0x5FC8F0; the press and its own loop to the release, 0x5FCD81): unless the
  whole level shows, the part centred on the tile under the pointer at the press and at each move,
  the pointer held inside the area (MCL-Q246); only the map's rectangle and the minimap shown.
- **The drawing** (`view_world_draw` 0x5FC4C0): (8, 8) to (600, 552) filled black, then pass after
  pass over the part and one tile around it: terrain, river, road (in its own tile, not 16 pixels
  lower as in the view), flat templates (plain: no owner's colour), shadows (which draw nothing: the
  cell they darken was cleared to 0, and 0 is not copied), bodies by layer, the fog's edges (which
  draw nothing in a game: **an unexplored tile is black, an explored one has no edge**), the
  symbols, then the corner's gems. Each pass draws a tile's piece at its full size into a 32 × 32
  cell and copies the cell small: column j the cell's column round(32 j / scale), the first row the
  cell's row 0, row i after it the row of line i − 1 (the pointer moves on after a row), a pixel of
  0 skipped.
- **At Expert View Earth** an unexplored tile's terrain, river, road and flat templates are drawn
  and the bodies of its decorations alone (`object_settings` +0xC: the classes of 0x63A854's list);
  its heroes, towns and other objects never.
- **The symbols** (`view_world_symbol` 0x5F80E0): an entrance tile's by its class (a hero's tile is a
  hero's, whatever he stands on: D-99): the artifacts 2, a hero 1, a mine 5 and its subclass (the
  abandoned mine's 7 gives the wood pile, A-73), a pile 12 and its subclass, a town 0; the Spell
  Scroll none; when the tile is explored or the kind revealed. The frame + 19 × the owner's colour,
  + 152 for none; the 32 × 32 picture (32 − scale) / 2 pixels left of and above the tile, cut as
  MCL-Q245 says. The legend's teleporters and gates are drawn by nothing.
- **The minimap** (`minimap_draw` 0x412C40 at the part's corner with the mines', heroes' and towns'
  flags): the revealed objects' tiles in their owners' colours over the unexplored; its box
  `radar.def`'s frame by the map's side and the zoom, x1, x2, x4: 36 none, none, 13; 72 none, 12,
  11; 108 10, 9, 10 (MCL-Q247); 144 7, 6, 5.
- **The clock:** the modal loop ticks the palettes (200 ms), seen when the map is drawn again; the
  objects' step stands still.
- **Sounds:** `view.wav` before the window (`adventure_spell` 0x41C5D4, 0x41C685: at the book's
  close), `button.wav` at each button's down (`button_press`), none at the minimap's press; with no
  music playing the terrain's track asked again at a message (0x5FCB55; it matters after the
  puzzle map: `MCL-STUB-121`).
- **Ours** (*provisional* where the agent chose): **`h3_map_view::world`**: `WorldLayout` (`[world]`
  of the layout file), `Reveals::of` (**the spell a parameter**, none the plain view, for the
  adventure options' button when play places it), `Part`, `Source::picture` (the tiles as a
  `compose::reduced::Reduced`, the minimap, symbols and gems as a `Scene`), `Open` (the window's
  input: `Answer`), `Canvas` (the back buffer and what of it is shown); `scene::cells` (one tile's
  pieces pass by pass, from the view's own code). `world::told`: what the engine told of the
  unexplored tiles, drawn beside play's view (§6.47). The client's profile corrects MCL-Q245 to
  MCL-Q247, `Bugs::Original` has them.
- **Seen** (the recordings): every reading above as read; the first comparison was exact but for
  the symbols' cut at the frame's left and top (MCL-Q245, read again and then drawn as read) and
  the level's button of the one-level map (MCL-Q248). Among them: Blue's gold mine hidden under his
  hero (D-99) and the abandoned mine's wood pile (A-73) at Advanced View Earth; the Spell Scroll
  without a symbol; the mines' and the towns' footprints on the minimap past the explored edge;
  the special grounds and the flat ore pit and gem pond at Expert View Earth; a button's press
  drawn at its down, its click at its release (a key's alike); the minimap's press drawing the
  map's rectangle and the minimap alone; what a symbol left on the frame shown again with the next
  whole screen; every close leaving the adventure screen as it was, the caster's points less the
  spell's cost (1 at these masteries), nothing explored and nothing revealed on the minimap.
- **Recorded** (`h3map.py world`, `clients/map/world/`, each twice, the whole screen compared): five
  situations: `world-casts` (36 × 36: Red's three Elementalists with Earth and Air Magic at Basic,
  Advanced and Expert and the book of both; a rectangle of The Mandate of Heaven, the seven piles,
  mines, two towns and two heroes of Blue's past the explored edge), `world-small`, `world-medium`,
  `world-large` and `world-huge` (shipped maps of 36, 72, 108 and 144, the last explored whole).
  Thirty-five recordings: the casts `earth-1` to `-3`, `air-1` to `-3`, `earth-2-x4`,
  `earth-3-x1`, `air-3-x4-past`; the closes `close-ok`, `-enter`, `-escape`, `-plain`; `small-open`,
  `-level`, `-x4`; `medium-open`, `-earth-3`, `-air-3`, `-earth-3-under`, `-map-press`,
  `-map-drag`, `-press-x4`, `-press-ok`, `-press-level`, `-key-enter`, `-press-off`; `large-open`,
  `-x4`, `-earth-2-x1`; `huge-open`, `-x1`, `-x4`, `-corner`, `-drag-remains`. Thirty-two with 0
  pixels differing, the three `large` with the button's 1 024 (MCL-Q248).
- **Not recorded:** the puzzle map from its button (`MCL-STUB-121`); the palettes' ticks while the
  window is open (the clock stands in a recording); the adventure options' button and V's own close
  by OK (V's by Escape is); a cast from a hero in a boat or on cursed ground (the book's own
  refusal, before the window); the status bar's hint left from before the book (the recordings
  empty it).

## 6.47 The view of the world in play (M6 T6g, 2026-12-21)

*Provisional.* View Earth and View Air chosen in the cast button's book are cast through the session
and open §6.46's window in place of the notice (`MCL-STUB-109` lifted; the engine casts them since
E12 T34a, protocol v147 tells the view).

- **The cast** (`crate::cast_play::closed`): `Session::cast` as the other casts without a target; the
  answer's `AdventureEvent::WorldViewed` (`mastery`, `view`) becomes `Closed::world`
  (`world_play::Cast`), the loop's cast (its spent points) `Closed::cast`, now never absent (every
  close of the book gives one). A refusal is the others': the engine's `CastReject` told, its box
  where the original has one.
- **The window** (`crate::window`, `crate::world_play::Hosted`, a `dialogs::Dialog`): at the book's
  close the map as it stands (the painter's art, live part, shapes, indexes and decoded assets) is
  copied (`Painter::kept`), `view.wav` played (`[map.cast]`'s `view_world`), the window hosted over
  the map (`dialogs::host`: the map's clock and cues go on under it), then the loop's cast given at
  the millisecond it closed: `Loop::world_closed` draws the lists, the status window, the minimap
  and the view again, spends the points and sets the adventure cursor (§6.46's order).
- **What it draws from:** the tiles the viewer has explored are play's own view's; the others what
  the engine told: `world::told::sights` the symbols (a pile, a mine with its owner, an abandoned
  mine, an artifact, a hero, a town), `told::art` and `Ground` Expert View Earth's ground
  (`WorldView::pictures`: the tiles' pictures, the decorations and flat objects, made a map's art by
  `ToldArt::world`), drawn by the same passes with the profile's fixes. Nothing told is kept past
  the window. `tests/world.rs`: on an engine's session of a writer's map, what the engine told
  draws the unexplored tiles and symbols of View Earth and View Air at Expert exactly as the whole
  map does (the recordings' way).
- **Without `ADV-QUIRK-88`** (`strict-fixed`) the engine tells a hero's tile twice, the object then
  the hero: both symbols are drawn, the hero's over the object's (tested so). **An explored tile's hero
  the same** (MCL-Q249 (b), the user, 2026-12-22; built at T9, 2026-12-23): the window reads the quirk in
  the session's rules, compiled by the game's profile (no wire change: `Session::rules`,
  `Source::beneath`), and draws what the tile records beneath a hero first. A boat still hides what it
  lies on, as the engine's sights. Under `faithful` nothing changes (`h3map.py world --drawn`: the same).
- **The minimap** colours every tile a revealed mine or town is recorded on and a revealed hero's, as the
  original's (since T9, §6.67; before it a mine's or town's entrance alone).
- **The puzzle map's button** shows play's notice over the window (`Notice::Puzzle`,
  `map.stub.puzzle`; `MCL-STUB-121`), closed by OK, Enter or Escape; the window stays.
- **The spell is a parameter** (`Hosted::open`'s cast, none the plain view), for the adventure
  options' first button (M6 T0's unplaced options) and V.
- **Sounds:** `view.wav` as the window opens (both rows of the ledger built), `button.wav` at each
  button's down, by the mouse or the key; the notice's OK its own.
- **Played:** `clients/map/games/world.window.txt` on `map/world/world-play.toml`'s map (72 × 72 with an
  underground, `world-casts`' heroes and objects) with `--drawn-cursor`: the Expert's View Earth
  (x1 by its key, x4 by its button, the minimap pressed, the underground and back, the puzzle
  map's notice, Escape) and View Air (OK), the Basic's View Earth (Enter), the Advanced's View Air
  (Escape). **102 of 102 frames read back exact, 102 of 102 changes the headless loop's, 128 of 128
  made afresh the same.** `book-casts.window.txt`'s View Earth now opens the window, closed by its
  Enter.
- **Left:** the puzzle map (`MCL-STUB-121`), V and
  the adventure options' buttons in play (M6 T0).

## 6.48 The combination question after a gain (M6 T6h, read 2026-12-21)

`MCL-STUB-111`: what `hero_give_artifact` 0x4E3070 asks in SoD where its question's flag is set.
Read: 0x4E3070 whole again, its 48 callers' arguments, and the order of the boxes, the gift and
what follows it in each handler of a human's visit; `market_buy_artifact_proc` 0x5ED9E0 at Trade.
Nothing here draws anything new: the box is §6.13's (GENRLTXT 733 with the combination's name and
its picture, style 2, centred, without the part's description: `h3_map_view::hero::assembly`).

- **The function** (`this` the hero; the artifact pair, the question's flag, the goal test's
  flag): the artifact equipped at the first position that takes it, else carried. In SoD (the
  map's version, game +0x1F698 ≥ 2) an **equipped part** of an owned hero whose combination has
  every part worn:
  - flag set, the **viewing player's hero, the combination's bit of the player's record (+0xE8)
    clear**: the question; its yes `hero_build_combination` 0x4DBF30 (position −1: one copy of
    each part from position 18 down, the combination equipped at its first position);
  - flag set, any other hero (or the bit set): **built at once when its player is a computer**
    (+0xE2 clear; every time, the bit not tested), left for a human;
  - then the bit set, with the flag or without.
  An artifact that **is** a combination, worn or carried, sets its own bit (setup +0x14). Then the
  goal test, with its flag.
- **The callers with the flag** (every one but the battle's with the goal test too):
  - the map's: `visit_artifact` 0x49F7E0 (the plain pickup, 0x49F8F2) and its conditions' three
    (0x49E921, 0x49EC2F, 0x49EEEA: no map reaches them), `visit_guarded_artifact` 0x49F070
    (after its battle 0x49F5B6, after its text 0x49F6B8), `grant_rewards` 0x49FA90 (Pandora's Box
    and the events: 0x4A04CF), `visit_sea_chest`, `visit_shipwreck_survivor`, `visit_corpse`,
    `visit_guarded_scroll` (two), `visit_spell_scroll`, `visit_treasure_chest`, `visit_wagon`,
    `monster_treasure`, `visit_warriors_tomb`, `bank_battle_reward` 0x4ABDC0 (each of the reward's),
    `seer_reward_give` 0x573C80, `hero_dig` (the Grail: no part);
  - the battle's end: `battle_capture_artifacts` 0x46A070 (the loser's worn artifacts, then its
    backpack, each: 0x46A0F8, 0x46A190; the goal test's flag clear), from `battle_end` 0x477782,
    over the battle's screen before its result window;
  - the windows': the market's purchase 0x5EDB11, the recruit dialog's and the Blacksmith's war
    machines, the Mage Guild's Spell Book (no parts); the computer's own purchases (0x524511,
    0x525030, 0x52509E, 0x52510B, 0x52552C, 0x525DB0);
  - `new_game_heroes` 0x4C03AC (the artifact bonus at a new game), and three beside the typed
    codes (0x4028F0, 0x4F49CB, a third in the battle's own: the Spell Book's test before them, not
    read further).
  **Without it:** the hero screen's and the meeting's give-backs at their close (§6.13), the
  starting armies (0x4C980A, 0x4C9830), the new game's artifact 129 (0x4C0189) and seven not read
  (0x40256B, 0x402591, 0x4025BF, 0x4F493E and three in functions the map does not name).
- **When it comes.** The question is a `message_box` of its own inside the gift, so it stands
  where the handler gives the artifact:
  - **after the visit's box, before what follows** (the object taken off the map with its sound
    and dissolve, the resources, the level-ups): every map visit but the rewards', the bank's too
    (its reward's message, the creatures and their army dialog, then each artifact, then the
    resources and the levels);
  - **the rewards' (`grant_rewards`) before the box that shows the artifact**: the loop puts each
    artifact's picture in the box being gathered, gives it, and shows the box after the last (or
    at eight pictures, before the eighth's gift: that one's question comes after its box): the original's order, kept in play by the user's
    answer (MCL-Q255 (a), 2026-12-22);
  - **the market's after the price is paid and before the window is drawn again** (0x5EDB11, then
    `market_wanted` −1 and the redraw at 0x5EDD12): the pair, the entry and the gold still show
    under it.
- **Sounds:** none of its own (`message_box` 0x4F6570: no site); OK's and Cancel's `button.wav` at
  the press (`button_press` 0x4568B8), through `h3_ui::message::Open`.
- **Ours** (*provisional*, the agent's):
  - **`h3_map_view::gained`** (pure): `completed` (what a gain completes, from the hero's details
    in the engine's view before the command and after it, and the player's memory: a combination
    gained remembered, a part gained and **worn** whose combination has every part worn asked
    once), `part_at` (the engine's position for its `Assemble`: the highest worn part's, the
    first the original takes), `pose` and `pose_find` (the question made the visit's **next
    question**: `timeline::Question` after its boxes, or before the box `shows_at` finds; what is
    left of the visit — the boxes from there, the gain, the levels, the object taken, the next
    decision — is its answer's, a yes' and a no's alike), `alone` (a visit the view tells nothing
    of: the question by itself at the walk's end), `FIRST` (its number among the visit's hosted
    questions, past every decision's). No change to the timeline.
  - **Play** (`crate::gain_play`): `Gains` keeps the hero's details as each of its commands begins
    (`Session::view`) and poses what the walk's visit, an answer's reward, a guards' battle's rest
    or Space's visit completed; the answer is play's own (the window's `Asked::Answer`, no decision
    of the engine's), its yes the session's `Manage::Assemble`, the hero's status after it shown
    where the visit's gain shows. The memory is the session's (`Session::combinations`, §6.13:
    the hero screens' and the meetings' too).
  - **The engine decides:** it takes no management command while a decision is open (a market's, a
    level-up, an army dialog: `GAM-DEC-001`), so a yes there waits (`Assemblies`) and is played
    once the decision is closed; nothing over the map shows the hero's worn artifacts meanwhile.
    A refusal is told in play's report, the parts kept.
  - **The market** (`crate::market_play`): the question over the window (`market::Open::tell`, a
    yes/no box; its answer `market::Answer::Asked`), the window given the engine's view only then;
    M7's town merchants have it with the window they lend.
  - **A record** (`engine::Gained`, `Played::gains`; `Painter::record_gains`): the questions of a
    SoD map's record, from its own details (`GameDetails`), the memory from the record's start (a
    hero screen's completing drop too), the answer the record's (an `Assemble` of it before any
    other command but an answer); a visit's first alone.
- **Seen** (the recordings): every reading above as read, each exact at its first run but as
  "Recorded" says.
- **Recorded** (each twice under Wine, 0 pixels differing):
  - **a purchase** (`h3map.py market`, `clients/map/market/`, the situation `market-gain`: the
    Knight of `market-black` wearing the other three parts of the Armor of the Damned, the
    engine's Rib Cage bought for 7 500 gold): `gain-ask` (the question at (240, 140), 320 × 320,
    over the window as it stood), `gain-yes`, `gain-no` (the window with the purchase after either
    answer), `gain-yes-closed`, `gain-no-closed` (the hero's artifacts after: the Armor in place of
    the parts; the four parts);
  - **a pickup and a reward** (`h3map.py frames`, `clients/map/sequences.toml`, scripted games
    played from their engine records): `game-gain-yes`, `game-gain-no` (`game-gain`: the Ring of
    Vitality beside a hero with the Elixir of Life's other parts: its box, the question in the
    millisecond of the box's close, the ring's dissolve in the answer's), `game-gain-box`
    (`game-gain-box`: Pandora's Box with gold and the ring: its question, the gold's box, the
    assembly's question, the ring's box, the dissolve).
- **Played:** `clients/map/games/gain.window.txt` (`--drawn-cursor`, on `clients/map/games/
  gain.toml`'s map): a pickup's question answered no and another's yes, the Black Market's yes with
  its assembly after the leave, Pandora's no before its boots' box, both heroes' screens after.
- **Several questions of one command** (M6 T9, 2026-12-23; `MCL-STUB-148`): each in its gift's order at its
  gift's place (`gained::places`, by the artifacts' pictures in the answer's boxes: `grant_rewards` pushes
  each as it gives it). In a reward the question stands before the box that shows the part, or **after it
  where the part is the box's eighth picture** (0x4A0458: at eight the box is shown, then the eighth given);
  a combination that two or more parts of one reward complete is asked at the last one's gift. In every
  other visit they follow one another after its boxes. An artifact is a part of one combination at most, so
  one gift never completes two. A record's visit poses all of its questions so too
  (`gained::rest_after`). Recorded: `game-gain-eight` (nine artifacts in Pandora's Box, the eighth and the
  ninth each a last part: the box of eight, the Elixir's question, the Cloak's, the ninth's box), twice, its
  22 frames exact.
- **A new game's artifact bonus** (the same stub; `new_game_heroes` 0x4C03AC, read and recorded): the first
  hero's gift asks **before the map shows, over the loading screen**: `loadbar.pcx` with nine pieces of its
  bar (two steps of `new_game_start`, one after the tiles, six of `map_objects_check` 0x504470: nine on every
  map), the box in the asked player's colours, the default cursor. The **viewing player** alone is asked: a
  single game's human, a hot seat's first (`current_player_first` ran before), a network game's host (its
  machine alone builds the game); another's combination sets its bit unasked.
  - *Ours* since the user's decision of 2026-12-23 (`MCL-QUIRK-100`): asked on the map, first thing in each
    human's own first turn (§6.70); over the loading screen only in the recordings' comparison (`h3-map-view
    start`: `[loading]` of `map/layouts/adventure.toml`). The engine tells the bonus's owner its artifact and place (§6.69), and
    the hero's details as the game began are compared with the same without it (`gained::completed`). A loaded
    game asks nothing.
  - *Recorded* (`h3map.py start`, `clients/map/start/`: every treasure banned but the Ring of Vitality, Red's
    bonus Artifact), each twice, the whole screen exact: `ask`, `held` (Enter held), `yes` and `no` (what the
    hero wears once the map shows). A hot seat with both humans' bonus so, looked at once: one question, Red's;
    Blue's parts kept, its record's bit set unasked. *Played:* `clients/map/games/start-gain.window.txt`.
  - *Left:* a computer's hero the original assembles at once; the engine leaves the parts.
- **A beaten hero's artifacts** (built 2026-12-28 by the client lane; synthetic data alone, never yet seen
  with the original's files): the hosted battle asks each combination they complete over the battle as it
  ended, one after another, then opens its result window, whose tune and clip wait
  (`h3_battle_client`'s `Asked::Assemble`, `Battle::open_assembly`). `crate::gain_play::Spoils` compares the
  humans' heroes' details before the battle and at its end; the viewer's winner is asked (`GameSeat::assemble`,
  `take_assembled`), another human's combination only remembered, its parts left. A yes is played as
  `Manage::Assemble` at the map's return, or once the winner's level-up is answered; the original assembles
  inside the gift. Hidden and recorded battles: `MCL-STUB-125`.
- **Not built:** an event's reward's box (play tells none yet, `MCL-STUB-14`: its question shows alone).
- **The computer's heroes** build a completed combination at once in the original, at every gift
  with the flag (purchases, pickups, spoils), the bit not tested; the engine builds none for them:
  the adventure's and the computer's lanes' to weigh (told in the task's report).

## 6.49 The descriptions held over the creature dialog's hosts (M6 T6h, 2026-12-22)

`MCL-STUB-101`, and the reviews' R2-5 (the hero screen and the meeting lacked them too). No new
reading: the creature dialog the army dialog runs (`creature_dialog`
0x4C6C50 at (119, 20), mode 1 of `town_garrison_click`, §6.3) is the battle's and the hero
screen's one (`creature_dialog_run` 0x5F47F0 over `creature_dialog_proc` 0x5F4850), whose right
press is read (E17 design §12.3, §12.4; §6.1): 0x200/0xE with the right button's flag on the item
under the mouse shows its description in a `message_box` of style 4 (a popup, centred, the viewing
player's colours): morale's and luck's lists built at the press with their pictures (`imrl82.def`,
`ilck82.def`), any other item's second text of the hint table without one, none for an item without
a text. `popup_run_held` 0x602A40 then hides the mouse and drops every input until the right
button's release, a left press or a left release, each taken.

- **Ours:** `h3_map_view::creature::Open` keeps the description over its dialog (`describe`: the
  text and the picture of the item at a point, none while its question is asked; `hold` with the
  box its host laid out; `describes`, `right_release`; its press, release, moves and keys then the
  popup's: dropped, or its end), its `boxes` the dialog's, its question's and the description's.
  A right press over the creature dialog of the army dialog (`h3_map_view::army`), of the hero
  screen (`hero::Open`) and of the meeting (`meeting::Open`) gives `Answer::Described`, the host
  lays it out (`crate::creature::popup`, the recordings' `h3-map-view creature --press morale`'s
  own) and gives it back (`describe`); the draws and the boxes in their order.
- **The hosts:** play's army dialog (`crate::army_play`, the three decisions: a group without room,
  a mine's guards, a garrison's exchange), hero screen (`hero_play`, over the map, the town, the
  market and the meeting) and meeting (`meeting_play`), no cursor under the description; the
  recordings' `h3-map-view army`, `hero` and `meeting`.
- **Recorded** (each twice, every box and the description's exact), the right button held on
  morale's or luck's picture of the creature dialog a stack's second click opened: `h3map.py army`
  (`army-guards`) `described-morale`, `described-luck`, and `described-released` (the dialog as
  before, still open); `h3map.py hero` `army-view-morale`; `h3map.py meeting` `view-luck`.
- **Played:** `clients/map/games/garrison-exchange.window.txt`, `hero-screen.window.txt` and
  `meeting.window.txt` (each now opens a stack's creature dialog, holds the right button on its
  morale or luck and closes it by Enter): every frame read back exact, no cursor under the
  description.
- **The recruit dialog's, the Hill Fort's and the Altar's** (M6 T9, `MCL-STUB-126` lifted): the creature
  type's dialog each runs modally (`creature_type_dialog_create` 0x5F4210) has the same procedure, so the
  same right press; it shows no morale and no luck, so every description there is a text alone.
  - **One path.** The popup's rules are the dialog's own now: `h3_ui::stats::Modal`'s inputs give a held
    description what `popup_run_held` 0x602A40 lets through (`hold`, `describes`, `right_release`, `boxes`;
    its presses, moves and keys through `held_input`), and `creature::Open`, a stack's dialog, keeps no
    second copy. So a window that runs either dialog passes its inputs on as before and adds the right press
    alone: `recruit::Open`, `hill_fort::Open` and `altar::Open` answer `Answer::Described`, their hosts
    (play's and the viewers') lay it out by `crate::creature::popup` and give it back (`describe`).
  - **The creature stands** while a description is held over its dialog, since the popup's loop runs no
    procedure of the dialog's. In play it went on stepping under one over the army dialog, the hero screen
    and the meeting too (since T8): `creature_steps::Clock` and the recruit dialog's own steps wait now, and
    wake the host for nothing (`due`).
  - **A key's close writes no status line** (found by the Altar's recording, then the Hill Fort's and the
    University's): each window's procedure hovers at a mouse message alone, so a dialog or a box closed by
    Enter or Escape leaves the line as it was before it, whatever item the mouse is over, until the mouse
    moves. Ours wrote the item under the mouse at every close; the three models do so at the mouse's own
    closes alone now (`hover_again`).
  - **A town's hire** (M7's, `crate::town_play` over the same `recruit_play::Recruit`) has it with this, no
    file of the town screen's changed but for one match arm of the recordings' host.
  - **Recorded** (each twice, exact): `h3map.py recruit` and `hill-fort` `creature-described` and
    `creature-described-released`, `altar` `creature-described` (held, released, closed by Enter): the right
    button on the attack's line. The closes by Enter with the mouse elsewhere: `hill-fort` `creature-enter`,
    `university` `refused-enter`. The harness reads the creature's frame under the description too.
- **Sounds:** none (`message_box` 0x4F6570 and `popup_run_held` play none; no button).

## 6.50 M6's closure: the windows and the session (M6 T8, fixer F1, 2026-12-22)

**The task.** The reviewers' findings on what a hosted window and the session under it do to each
other (`R1-3`, `R1-7`, `R1-8`, `R2-2`, `R2-3`, `R2-10`, `R3-1`, `R3-2`, `R3-8`, `R4-2`, `R5-2`,
`R5-6`, `R5-7`, `R6-3`, `R6-6`, `R7-1`, `R7-4`, `R7-5`, `R7-9`): one shared part in place of a fix
per window. The map client only; every choice below *provisional*.

**The original's** (read again for the callers, `scripts/exe.py callers`): `dialog_proc_base` 0x41B1C0
ends its dialog once `turn_timer_expired` 0x557AA0 says so, or on a message kept from the network
(design-m8 §8.25), through the dialog's vtable +0x38. Its 30 callers are every dialog M6 and the
shell's host show in play: the hero screen, the garrison's dialog, the creature and split dialogs, the
spell book, the University (the Transformer's procedure), the Tavern, the four market screens, the
Thieves' Guild, the Shipyard, Town Portal's list, both target dialogs, the system options and Save's
screen; the recruit dialog, the exchange screen, the town screen, the message boxes and the level-up
test the timer themselves (survey `E16-timer-survey.md` §4, §5). What the close answers: 0x7801,
the Cancel, for most (`dialog_end_on_time_expired` 0x41B190); 0 for the University
(`dialog_close_on_time_expired` 0x5F1180) and the two target dialogs (0x491AC0, 0x491EB0: no tile
taken, so 732's box). Town Portal's list has no close of its own: its caller takes 0x7801 for the
town's place in the list and reads past it (a memory error of the original's at the turn's end, not
followed).

**The session under a window** (`crate::dialogs`): `host` takes an `Attended`: a `Dialog` that also
says what the session tells it (`passed`, a window's `Session::passed`) and how it is shut from
outside (`shut`). Each pass of the host, after the dialog's own tick, `attend` reads the session: a
message kept on another player's turn (`Session::kept`, as §8.28) or the turn the window was opened in
over (`Session::tick`: its time ran out, the game ended, the viewer's next turn begun) shuts it with
its cancel and a line in play's report; so does the session's error. Reading a server's session also
drains its frames and sends the seat's keep-alive (§8.33's "Not covered" lifted). A battle of the
viewer's or its next turn then waits for the view alone: MCL-Q104 (b) holds for a window that
outlives its own turn too. The hero screen's and the town screen's own readings on another's turn
moved here; the host's dialogs (`play::Watched`) close at the viewer's own turn's end too (E27 M5 T1b
left it, "the original's not read").

- **Nothing is sent at such a close.** The turn is over: the session answered an open decision with
  the engine's default as the turn ended, and takes no command of the viewer's. The window's closing
  answer is sent only while the decision it opened on is open (`window::settled`, for every window).
- **An artifact held on the cursor** at that moment stays where the engine has it, where it was picked
  up: the pick-up was never told. The original gives it to the hero's first free position or the
  backpack's end (the hero screen), to the visitor (the meeting); the user kept ours, at every other close
  too (§6.57). The combinations asked of are kept.
- **The spell book** closes on no spell, one whose targets were still asked too.

**The loop's own dialogs** (`Loop::dialog_timeout`): the host's expiry closes a cast's target dialog
and Town Portal's list free (`cast_closed`; the target dialogs' 732 box is not shown, as play's expiry
closes any box at once) and a Shipyard's dialog with its visit's end, then the expiry's box opens.
**A target refused** (`Loop::refused_cast`): the engine's or the host's refusal of the tile or the town
chosen shows the original's box of it, else closes the dialog or the list free; Town Portal's list had
no such branch and ended play.

**A window that does not open** (`Hosted::unopened`, `Replay::window_failed`): the question's box, its
window's notice (`crate::notice`), opens in the window's place; its OK closes the decision with the
notice's closing answer. Before, the decision was closed at once with nothing shown.

**A decision open as a view begins**: a server's seat re-taken with a window's decision open closes it
with the engine's default and a line in the report before its record is read, since nothing of the view
asks it and the engine refuses all else. E24 M8 T8a built the same beside this section
(`window::before::close_open`, `MCL-STUB-58`, design-m8 §8.50; a battle its default begins fought first);
the merge keeps that one, and this section's own (`MCL-STUB-128`) is gone.

**The view opened again under a window** (design-m8 §8.50: a re-join whose messages do not follow the
view's): `KeptMessage::Anew` closes the window on the viewer's own turn too, not only on another's; its
closing answer is refused by the session (`play::link::ANEW`), and the next view closes the decision.

**A server's view takes no pick-up** (`Session::artifact_moves` false over a server, `MCL-STUB-106`):
a press on an artifact closed the hero screen or the meeting. **A garrison hero's** held artifact is
read as one's on the map (`crate::held::read`).

**A new hosted window** implements `Dialog` and `Attended` (`passed` its session's, `shut` its cancel)
and is boxed as an `Attended` in `crate::window`: without them it does not compile. It gets the turn's
end, the kept messages, the keep-alive, the notice where it does not open and the one closing answer;
a line of `WINDOWS` in `play/tests/hosted.rs` puts it through the shared tests.

**Tests:** `play/tests/hosted.rs` (every window: the turn's end, the connection's drop, a refused and a
late answer, the held artifact, one closing answer; a Black Market's over the loopback server: the
keep-alive, the turn's end, the seat re-taken), `play::tests::the_viewer_s_own_turn_s_end_closes_the_
host_s_dialog`, `timeline/tests/timeouts.rs`, `played_targets.rs`, `hosted.rs`' window's question.

**Sounds:** none of its own (the shut dialogs' buttons are not pressed).

**Played** (M6 T8, F3): `clients/map/games/turn-ends.window.txt` (the minute run out under a market
window, Town Portal's list and a held artifact; `h3play.py --duration 0`): each closed by itself at
the minute, nothing traded or cast, the box over the map, the helmet in the backpack on day 4 (§6.52).

**Left:** the turn's end in a recording (no recording lets a turn run out with a window open); the
decision asked at a view's start (`MCL-STUB-58`); the held artifacts over a server (`MCL-STUB-106`).

## 6.51 M6's closure: the map after a cast or a window (M6 T8, 2026-12-21)

The reviewers' findings R4-1, R4-3 to R4-8 and R7-3 on what the map holds once a cast's or a hosted
window's drawing is over. Nothing new read but the two step-sound sites again; nothing recorded: play
alone is changed, but for the mouse-over's boats. Every rule and name here *provisional* (the agent's).

- **The reach is asked again after every hosted window** (R4-1): `Loop::dialog_gone`, the one place
  every hosted window's close passes (`Closing`: the book's, the hero and town screens', a visit's
  window's, the System Options'), counts it among the host's answers taken (`reach::Stand::answers`), so
  the selected hero stands anew: the next click or mouse-over asks `GameQuery::Moves` again, and a walk
  refused before it is asked again. A cast is such a close (its target is chosen before any reach can be
  asked), a worn artifact, an army's exchange, a skill bought too. One query more after a window that
  changed nothing.
- **A jump's rest** (R4-6): a landing and Dimension Door's miss (GENRLTXT 71) only subtract their
  points, so the loop asks the reach where the hero stands at once (`Loop::cast_points`) and the hero
  can still move only if a tile is reached (`hero_can_move` 0x4E5F30's test by the engine's search); the
  points alone until a server answers. A later screen's close, whose rows go by the points, keeps it
  while the points are the same (`Loop::relist`). *Left:* a view set up again in that turn (a game
  loaded, a seat taken again) goes by the points until the next cast or day.
- **What a reveal tells beside its tiles** (R4-3): `engine::played` keeps each cast's boats and
  `Sighted` of a live view's record apart (`Played::casts`, `timeline::CastSeen`), so the next walk no
  longer tells them; `paint::live_told` returns the last cast's, play gives it with the cast
  (`Cast::seen`), and `Loop::cast_reveals` lays it over the map as a walk's first step does: before a
  landing's dissolve (into the view with them), at a miss's box's close, before a boat's sinking. A
  record drawn on its map's file, whose player shows no cast, keeps the next walk's.
- **The mouse-over's boats** (R4-4): beside the heroes' places (`Hover::place`) each mouse message
  brings the mouse-over's empty boats and whether each hero sails up to the map's (`Hover::moor`): a
  boat summoned, sunk, boarded, left or built gives its tile the boat's class, and a hero who boarded
  in the view the cursors of the sea. Recordings too: `hero_show` 0x4D75D0 and `hero_hide` 0x4D76E0
  write the class at once.
- **Sounds** (R4-5): a flying hero's walk plays `horse10.wav` (the manager's +0x388) in place of the
  terrain's, at the walk's start (`hero_move_loop` 0x407D03) and at a step's end onto another terrain's
  music (`hero_move_step` 0x4813B0): Fly's level on (+0x112) or Angel Wings worn, never in a boat
  (+0x105 bit 18: the water's own; read again, the ledger's two rows said "or at sea"). The engine's
  walk tells it (`Move::flying`: the day's spells and the worn artifacts' `flying` effect as the command
  is taken; `Sound::fly`). A computer's hero's flying no view tells: the terrain's.
- **A charged miss with no box** (R4-7, `strict-fixed` alone): Scuttle Boat on a hidden tile without a
  boat (`ADV-QUIRK-52` off) is the engine's `CastFailure::Target`: charged, the tile revealed. The
  dialog closes with no box, the spell points spent, the tile shown; every taken cast keeps the tiles it
  revealed (Dimension Door's hidden miss at its 71's close).
- **Which spells take a target** (R4-8): `cast_play::targeted` asks the ruleset
  (`AdventureSpell::targets_at`), the book and its close alike.
- **What a window changed beyond its visitor** (R7-3): a visit's window's close tells the map what a
  screen's does (`Closing::after`, `engine::town_after`) when the engine's views at its opening and
  its close differ in another own hero (`engine::others_changed`: a hero come, its army, details or
  facts): a map Tavern's hire as before, now a meeting's other hero, whose choice then shows its army and
  skills after the meeting. The visitor's own change stays the answer's gain.
- **A new hosted window gets all of it** by closing through `Closing` and, for a visit's, by its
  `HostedWindow` with its hero; nothing to add.
- **Played** (`h3play.py`, `--drawn-cursor`): `book-casts.window.txt` and `book-targets.window.txt`
  each end with a walk by the mouse after Town Portal's landing (the reach asked again at the
  dissolve's end, 165 and 71 tiles; the tile below the entrance clicked, its path, the walk taken): 204
  of 204 and 250 of 250 frames read back exact, as many changes the headless loop's, 257 and 301 made
  afresh the same; `meeting.window.txt` ends with the Ranger chosen in the hero list, its status window
  with the twelve Pikemen and the helm's defense the meeting gave it (64 of 64 exact, 74 afresh).

## 6.52 M6's closure: the windows' input, keys and cursor (M6 T8, fixer F3, 2026-12-22)

**The task.** The reviewers' findings on what a hosted window does with the mouse, the keys, the
cursor and its pictures (`R1-5`, `R1-6`, `R2-1`, `R2-8`, `R3-7`, `R5-1`, `R5-4`, `R6-1`, `R6-4`, `R6-5`,
`R7-2`, `R7-6`, `R7-8`), each in the part the windows share where there is one. The map client, `h3-ui`
and `h3-sdl`; the shapes *provisional*, the original's behaviour as read.

**What a frame draws it decodes** (`crate::decoded`, R2-1). The creature dialog's Dismiss puts its
question up as a mere change of the drawing, so no answer had its box's pictures decoded, and the next
frame ended play. `decoded::paint` draws a window's draw list and decodes first what its batch lacks:
the nine windows draw through it. What a host decodes before (`decoded::draws`, as a window opens) only
finds a missing asset early. **A frame that cannot be drawn** closes its window with its cancel and a
line in play's report (`dialogs::undrawn`); play goes on. That holds for every dialog `dialogs::host`
runs, the host's own too.

**A held popup** (`popup_run_held` 0x602A40, read again: its loop ends at the message type 0x40, the
right button's release, 8, the left's press, or 0x10, the left's release; every other is taken and
dropped, the mouse hidden meanwhile). In every window with one (the army dialog, the recruit dialog,
the hero screen and the spell book over it or alone, the meeting, the University, the Tavern, the
markets, the Thieves' Guild): the left button's press or release ends it and its click is dropped; a
key let go under it lets the window's button it holds go without its click (the client's rule,
CLT-Q39 (b), as the battle's: `Open::let_go`; before, the release was lost, the button stayed held and
the dialog took no press until that key was hit again, which in the Tavern hires); the cursor hides
(the markets', `Market::hides_cursor`, was missing, their OK box's default cursor too,
`Market::boxed`). The models hold the rule (`h3_map_view`'s `right_release`, called by the left
button's inputs; `hero::Done::Ended` and `LetGo` for the hero screen and the meeting), the Tavern and
the guild their hosts. Not here: the town screen's own popups (`h3_map_view::town::sequence`, M7's).

**The hands** (`dialogs::Hands`, R3-7, R1-6): the mouse's point and either key of Shift and Ctrl,
followed by a host's every input before anything else reads it, whichever of its windows takes it, and
handed to a portrait's hero screen as it opens (`HeroScreen::handed`). A window that opens over the
map is given the modifiers held then as its first inputs after the mouse (`dialogs::give_modifiers`).
In the army dialog and an exchange Ctrl splits as Shift does (R1-5, 0x5D05F0, §6.3); in the hero screen
and the meeting Shift alone.

**The keys a window took** (`h3_sdl::Window::held`, `window::HeldKeys::follow`, R7-2): the window keeps
the keys down whoever waits for its events, and the main loop brings its own reading up to date with
them before each wait. A key that went down in a hosted dialog or a battle and is still down after it
repeats on the map as a held key (Escape held over the spell book, which closes at its press, quit
play at its first repeat after); one let go there is let go on the map, Ctrl too (each plain hotkey was
dead until Ctrl was hit again).

**A refused artifact move** (`move_refused` of the hero screen's and the meeting's models, R2-8): the
model takes the swapped artifact onto the cursor at the press, before the session answers. Refused
(the turn's time ran out before it), every artifact is where the engine has it: none is held, the
screen is given again from the engine's view. A question's assembly refused after its move was taken
keeps what the move left on the cursor.

**The bar's products** (`h3_ui::scrollbar`, R6-4) in 64 bits: a market's bar has a tick for each unit
of the treasury, and 89 pixels times 24 129 030 is past 32.

**The scripted window games** (R7-8): an `expect <text>` line in a command file (`h3play.py`) names a
line of play's report, in order, and a file with one is checked whole: a refused command, a window
that did not open or lay out, a frame not drawn that no `expect` names fails the run. *What the
read-back holds:* "n of n frames exact" is said of the map's frames; no frame of a hosted window is
read back (§6.11 to §6.39 read as if they were), so the windows' pictures are the recordings' and the
shots', their answers the report's.

**A lone human's day after a run-out** (found by `turn-ends`, the first timed game of one human played
in a window; a fault since M5 T8's `R1-1`): the view was left at the expiry's box's close and the next
one set up from before the new day, whose start only a hot seat's cover begins. So the player played
day 2 on day 1's map and date, and at that day's box's close the start played into a turn already over
(since design-m8 §8.51 with a second box). Now it is the next day in place, as after an End Turn
(`Viewed::end_turn`; the timeline keeps an expiry a turn since E24 M8 T5c1). The session's clock is held
from the run-out, or from an End Turn, to the new day's start on the screen, as a hot seat's is: the
day has its whole minute, as the original's (`turn_timer_start` 0x4C78F0 at each human's start). A
server's clock runs on (MCL-Q167). A hot seat down to one human still leaves the view (its next is
covered).

**Played** (2026-12-22, release build at 5a542ff5f, `--drawn-cursor`, every `expect` met, the map's frames
read back exact; the counts vary by a few with the machine): market 64, guild 38, black 39, tavern 60,
university 67, meeting 49, garrison-exchange 48, book 58 (its second half, dead since T5f1, again:
Summon Boat's refusal's box is closed now), turn-ends 175 (three days run out, one box each, each next
day its whole minute).

**A new hosted window** draws through `decoded::paint`, keeps a `Hands` where it reads the mouse or a
modifier, ends its popup at the left button too and lets a key go under it, and says `hides_cursor`
and `boxed`; a line of `WINDOWS` in `play/tests/hosted.rs` tests the popup's rule, the cursor and the
keys on the first point where a right press holds something.

**Tests:** `play/tests/hosted.rs` (`a_held_popup_hides_the_cursor_until_…`, `a_key_let_go_under_a_
held_popup_…`, `a_creature_dialog_s_dismiss_draws_its_question_…`, `shift_and_the_mouse_are_the_same_
hands_…`, `ctrl_splits_in_the_army_dialog_alone`, `a_refused_swap_holds_nothing_…`), `dialogs/tests.rs`,
`window::tests::a_key_a_window_took_is_held_on_the_map_after_it`,
`play::tests::a_turn_run_out_with_one_human_is_followed_by_its_next_day_in_place`, the models' tests, `h3_ui`'s
`scrollbar`, `tavern` and `university`, `h3_sdl`'s `the_window_keeps_the_keys_down_…`,
`capture/test_h3play.py`.

**Sounds:** none of its own (a button let go plays none; the popup's end none).

## 6.53 M6's closure: the visits and the facts (M6 T8, 2026-12-22)

The reviewers' findings R1-1, R1-2, R1-4, R1-9, R5-3, R5-5, R5-8, R5-9, R6-2 and R7-7: common visits
that play did not finish, and facts the client held where the engine has them. Nothing new read,
nothing recorded. Every rule and name here *provisional* (the agent's).

- **A random dwelling is what it became** (R1-1; `MCL-STUB-1` narrowed to the artifacts): the view
  tells a random dwelling's drawn type (E08 T94a), but the client kept its file's class (216 to
  218), so its hire fell to a visit's notice, whose OK declined it, and its guards were named by
  the random template's subclass. `engine::became` now gives it the class and subclass of its type
  (`engine::dwelling_class`: the import's table, crate-private there, kept as the creatures' numbers
  are and checked against the import by a test) and the game's last template of them
  (`random_dwellings_resolve` 0x502B60, §2.9), at a start and at a reveal: its question, its guards'
  name, its hint, its sound and its picture (whole, `Drawn::own`) are a placed one's. A dwelling
  type the original has none of is asked by its offer all the same, without a name. *Left:* in play
  its cells stay its random template's (2 by 1, both an entrance) until the view's art can hold the
  game's template beside the told ones; a map's file shows the Angel Portal unmoved.
- **A level-1 dwelling's Yes** (R1-2): the live question takes from the answer's events what became
  of the free creatures, as a record's did (`visits::live`, `joining`): GENRLTXT 424 joined, 423
  none left, 426 no room, each a box; no such event (the hire dialog opened), none.
- **A deserted Refugee Camp** (R1-4): `ObjectEmpty` at class 78 is a find of its own
  (`Find::Deserted`): ADVEVENT 44 with the camp's name (`map.find.deserted`), in play and in a
  record.
- **The town's boat** (R5-5): its dialog's price is `TownParams::boat_price`, what the engine charges
  (`shipyard::town_price`): its gold and wood shown, the dialog's two places, Build enabled while the
  treasury holds every resource of it. `shipyard::PRICE` is the recordings' alone. The University's
  price and gold are in the rules' gold (`university::gold_of`), the Tavern counts a worn artifact
  whose slot a backpack carries (not the book nor a war machine, by the slots' flag), and the hire's
  cards take the war machines' steps by the creature's flag (R1-9).
- **An artifact bought sells at once** (R6-2): `market::Open::after` brings the hero's artifacts'
  prices, offers and names up to the view with the artifacts themselves (`h3_ui::market::Open::sales`),
  so one bought on screen 2 has all three on screen 3.
- **A map's rumour without the map's file** (R5-3): told with its text since T9 (§6.67); a rumour the map
  gives no text is GENRLTXT 217's frame round nothing, as the original's.
- **Recruit's hint** (R5-9 (a)): in the fixed profile the selected offer's, so with the first offer
  missing the second's shows at once; the original's stays the slot last pressed.
- **A click on an own Shipyard** (R5-8): built at T9 (§6.65; it was `MCL-STUB-135`).
- **The layout's names** (R7-7): `AdventureLayout::names` are the layout file's own strings, read by
  their keys and extensions as it parses, so that the asset gate finds and decodes every table's,
  a window added later among them; a font without its `.FNT`, a palette without its `.PAL` and any
  other name neither a `.PCX` nor a `.DEF` is refused at the parse in every table. Which of a
  picture and a DEF a key wants is checked field by field as before (`dialog_names`), not for T1's
  to T5's tables.
- **Tested on play's own path**: `script/tests/visits.rs` (needs the installation: GitHub skips it)
  lays a step's question out from the session's frames, answers it as the window does
  (`paint::asked_at`, `window::wire_answer`) and lays the reply out again: a Guardhouse's three
  boxes, random dwellings of level 1 and 3 over nine seeds (the Golem Factory's guards' question
  among them, under its own name), a camp bought empty.
- **Played** (`h3play.py`, `--humans 0 --drawn-cursor`, one run): `visits.window.txt` on
  `visits.toml`: the random dwelling a Guardhouse, drawn as one and flagged Red's, "14 Pikemen join
  your army.", then none left; the Refugee Camp's nine Lizard Warriors bought in the hire dialog,
  then deserted: 169 of 169 frames read back exact, 199 of 199 made afresh the same, 169 of 169
  changes the headless loop's; the shots looked at.

## 6.54 M6's closure: the hero screen and the meeting (M6 T8, fixer F5, 2026-12-22)

**The task.** The reviewers' findings on the two models (`R2-4`, `R2-6`, `R2-7`, `R2-9`, `R2-11`, `R2-12`,
`R3-3` to `R3-6`), MCL-Q215's answer, the University's Escape and what F3 left. The map client only; the
shapes *provisional*, the original's behaviour as read.

**A hero the open decision does not hold** (R3-3; `h3_map_view::hero::managed`; **replaced at T9,
§6.60: the engine takes its changes, as the original**). Over the meeting, the army
dialog or a garrison's exchange a portrait's hero screen lists the whole kingdom, and the original
switches to any of its heroes and takes their moves (0x4DE358 and 0x4DE369 test only a selection and a
held artifact). The engine manages the decision's own heroes alone (GAM-MAN-001), so the list stays the
original's and every row opens its screen, but a hero the decision does not hold **shows as on another
player's turn** (`Screen::waiting`, design-m8 §8.25): its slots, Split, Loose, Tight, Tactics and the
arrows disabled, no pick-up, no combination's question; its boxes, creature dialogs, quick views and
spell book as ever. Before, each of its moves was offered and refused.

**The Scholar's box** (R3-4; `h3_map_view::scholar`; `meeting_scholar` 0x4A2940 read to its end,
0x4A2AD7 to 0x4A319B): `visit_hero` 0x4A289A calls it after the walk's stop and before the exchange
screen.
- The spells either hero learned are kept for a human current player (`player_is_human_both`
  0x4A2A6B, 0x4A2AB4); none, no box.
- **The teller** is the hero of the greater Scholar level, the visitor on a tie (0x4A29AC). The text:
  GENRLTXT 140 with its name; what it learned: 141, the list, 143 with the other's name; between both
  "," (0x660DB4) and 142; what it taught: 148, the list, 149; "." (0x6603EC). A list is sorted by the
  spells' levels, the highest first (corrected by a recording, §6.59), then their names' bytes (0x4AFCB0), ", " (0x66032C) between two and 142 before the last.
- **The box** is `message_box_pictures` 0x4F7690's, centred: the teller's Scholar (type 20, 56 plus its
  level), then of the learned at most the greater of 4 and 7 less the taught, then of the taught at most
  the greater of 3 and 7 less the learned (type 9): never past the box's eight.
- Ours: the visit's `LearnSpell`s before its `MeetingOpened` (`scholar::of`, kept with the visit,
  `Visit::scholar`), the box before the question's window (`Found::first`), its OK opening the meeting.
  A record drawn has it since §6.59 (`visits::Told::Scholar`: the box alone). With an ally's hero both halves
  since T9 (§6.67); until then the visitor's own alone.

**An ally's backpack** (R3-5). The arrows (`swap_button_click` 0x5B10D0, no owner test) reorder the ally's
own backpack; the engine takes no change of an ally's things. In play they turn it **in the window
alone** (`meeting::Open`'s `turned` over `Meeting::bag`), over a server too; a gift onto a place shown goes to
that place of the engine's order, and one taken before the first artifact shown moves the turn on with
it, so that what shows stays.

**Before SoD** (R2-4) no worn combination or part asks on a right press (the game's +0x1F698 below 2,
§6.9): the hosts clear `Screen::asks`; play knows SoD's combinations on every map. *Corrected by §6.59:*
that version is never the map's format; every game play hosts, a server's too, is SoD's.

**The creature dialog over a window** (R2-6; `h3-map-client`'s `creature_steps::Clock`, one for the hero
screen, the army dialog and the meeting): its creature steps at each 100 ms of the host's clock from its
first pass on, as the recruit dialog's cards (§6.4), and stands while its Dismiss asks and in a held one
(`popup_run_held` runs no procedure); the host wakes for it (`Dialog::due`). The cursor over it is the
default one with the frame its hover set. *Not read:* the hero screen's own cursor after it closed (the
adventure arrow again). The recruit dialog's own creature dialog steps its creature too since T9 (§6.57).
**With an artifact held** (R2-7) the hero screen's creature dialog takes the hero without it, as the
screen's own numbers do (`hero_remove_artifact` at the pick-up); no recording holds this.

**Split across an artifact's change** (R2-9, confirmed): `hero_screen_proc` calls `hero_screen_refresh`
0x4E1A50 at three places only (0x4DD58B and 0x4DE3B9 for the formation's and Tactics' clicks and another
hero's row, 0x4DDA57 for the creature dialog's close), and `hero_screen_redraw_stats` 0x4E16D0, which a pick-up, a drop
and a combination's yes call, writes the primary skills, luck and morale alone. So a stack selected keeps
its Split enabled across them.

**A window closed by the turn's end** (F3's leftover; `Session::closing_view`): what its close tells the map
is the view as that turn ended, kept since E24 M5 T8 where the next view starts from. The engine's view
is a day on by then: the resource bar showed the next day's income under the expiry's box.

**The University's refused slot** (§6.32): its box is `message_box` of style 1 (0x5F0B2B), whose OK has
one hotkey, Enter (recorded, the Hill Fort's `told-none-escape`); Escape closed it here.

**Not built here** (R3-6), built at T9 by two moves (§6.57): an artifact worn could not be swapped onto the
other hero's combination where the displaced one does not fit back on the giver (`CannotReturn`,
HER-ART-005: the engine's move is one swap); the original lights the position and leaves the combination on
the cursor.

**Tests:** `play/tests/hosted.rs` (`a_hero_the_meeting_does_not_hold_…`, `before_sod_a_set_worn_whole_asks_
nothing`, `a_creature_dialog_over_a_window_steps_…`, `a_creature_dialog_counts_no_artifact_held_…`),
`script/tests/visits.rs` (`what_scholar_taught_comes_in_a_box_before_the_meeting`),
`play::tests::a_turn_run_out_with_one_human_…`, `h3-map-view`'s `tests/meeting.rs`, `hero.rs` and
`university.rs`. The first two files need the installation: GitHub skips them.

**Played** (`h3play.py`, `--humans 0 --drawn-cursor`, one run each, every `expect` met; the shots looked at):
`meetings.window.txt` on `meetings.toml` (the Scholar's box, a hero the meeting does not hold, the creature
dialog stepping, an ally's hero with its backpack turned and a gift onto its third place): 75 of 75 of the
map's frames read back exact, 83 of 83 afresh, 75 of 75 the headless loop's; `turn-ends.window.txt`
(`--duration 0`): 170 of 170, 195 of 195, 170 of 170, day 3's gold under the expiry's box after the hero
screen.

**Sounds:** none of its own (the box's OK is the standard button).

## 6.55 A whole hot-seat game that opens each of M6's windows (M6 T7, 2026-12-22)

M6's exit asks for a hot-seat game that opens each of its windows through play, every command the
engine's. Built as M5's and M7's T7 (design §5.38, §5.39; design-m7 §7.57, §7.58): **T7a** the game
headless by `h3_map_client::script`, **T7b** the same game in play's window by mouse and keys. A
situation, a script, a command file and a test; no library code.

- **The map** (`clients/map/games/windows-game.toml`, 36 × 36, its header says what stands where):
  every object a window of M6's needs on the way of four heroes, so that the game takes four days.
  Red in the west: a Knight with a full army of seven (the join's army dialog) near level 2, one
  part of the Admiral's Hat worn and one carried; a Barbarian (a neutral class: both of the Altar's
  screens) with two parts of the Bow of the Sharpshooter worn, the third on his way. Blue in the
  east: an Elementalist of 100 spell points south of a lake with a Shipyard, a Wizard, two towns
  (Town Portal's list).
- **The game** (`clients/map/games/windows-game.txt`, 81 lines, 87 commands accepted, none refused,
  two battles; the start of day 5 its end, the script's last day):

  | Window | Day, player | What the game does in it |
  |---|---|---|
  | hero screen | 1, Red | the Necklace onto the neck, the combination asked, yes; two stacks swapped |
  | hero screen | 1, Blue | a stack split, the tight formation |
  | hero screen | 3, Blue | Dismiss (the hero hired on day 1) |
  | a level-1 dwelling's question | 1, Red | the Guardhouse: yes, 14 Pikemen join free |
  | recruit dialog | 1, Red | the Griffin Tower: two of its seven Griffins |
  | recruit dialog, the machines' | 2, Red | the War Machine Factory: the Ballista, then left |
  | Altar of Sacrifice, a level-up over it | 1, Red | the Centaur's Axe, level 2's offer, three Wolf Riders |
  | Freelancer's Guild | 1, Red | an Orc for gold |
  | spell book | 1 and 3, Blue | Visions (no target), Dimension Door, View Air, Town Portal |
  | view of the world | 3, Blue | View Air's |
  | Dimension Door's dialog, Town Portal's list | 3, Blue | a landing; the second of two towns |
  | Shipyard | 1, Blue | a boat built, boarded, sailed on day 2 |
  | University | 1, Blue | Leadership |
  | Tavern, its Thieves' Guild | 1, Blue | the first offer hired; the rankings and the rumour asked |
  | army dialog, a join's | 2, Red | the Centaurs with the Knight's full army: his Dwarves left |
  | army dialog, Leave Guards | 2, Red | his own Sawmill: five Pikemen |
  | the combination question of a gain | 2, Red | the Angel Feather Arrows picked up: yes, the Bow |
  | Trading Post, its transfer | 2, Blue | wood for gold; three ore to Red |
  | Black Market | 2, Blue | its first artifact |
  | meeting | 3, Red; 3, Blue | two stacks swapped, the Bow given; a stack given before the dismissal |
  | garrison's exchange | 3, Red | his Monks left, its Halberdiers taken |
  | Hill Fort | 4, Red | the Swordsmen alone, then All |
  | level-up on the map | 4, Red | after the savage Pikemen, by Auto Combat |

- **What each line did stands under it** (*provisional*, the agent's format): a `#=` comment, the
  facts of its player's that the line changed (the treasury, the window the engine's decision
  opens, each own hero's tile, army, formation, spell points, level, experience, primary and
  secondary skills, worn and carried artifacts, the garrison's and the mine's troops, the boats
  seen, the day), and a `#~` comment where it changed the other human's (the day's income, the
  transfer's ore). The test makes both from the engine's view after the line and compares the
  whole: a change not told fails as one told and not made. When they differ the script as played is
  written to the temporary folder, to be read against the rules before it is kept.
- **Checked besides** (`script::tests::windows_game`, no installation needed but for the drawing
  check): each window of the table opened by its player (the decisions by name, the casts by their
  commands); before each cast the book's row (the spell points then fall by its cost) and its
  target among the engine's `CastTargets`; at the Tavern the guild's rankings and the rumour; each
  seat's view the engine's `observe` after every line but while a battle is held; the replay
  verified and pinned (89 commands, day 5, 0x9cf370859270f2ae: the window game's); both records
  read by the record player's reader, the views' pictures as told and, on the installation, drawn
  as on the file.
- **Facts of the engine that shaped it:** a dwelling's, a factory's hire is a question first
  (`answer offer accept`) and the factory's dialog stays open after a purchase (`answer hire
  close`), a dwelling's closes with it; the commands' creatures are the packs' indices (the
  Ballista 119, not 146); an artifact and a Tavern are visited from the tile beside them; a map
  garrison's slots are `m:<slot>`, the open exchange's (`m<index>:` before E12 T44).
- **In the window** (T7b, `clients/map/games/windows-game.window.txt`, `h3play.py --drawn-cursor`,
  about nine minutes): the same 89 commands by mouse and keys, each input under the script's line
  it gives; the replay and both humans' records byte for byte the script's, every view's frames
  read back exact, every frame made afresh the same, every change the headless loop's. What it
  opens without a command: the Tavern's Thieves' Guild (level 2: Blue's two towns' Taverns), the
  view of the world, the level-up over the Altar, and in the garrison's exchange a stack's creature
  dialog with its morale's description held by the right button (§6.49).
- **The window's ways found by it:** a day begins with the hero list's first hero chosen (the list in
  the order of the hero types: Blue's Wizard before its Elementalist), and a chosen hero's slot opens
  its hero screen, so a walk's hero is chosen by its slot only when another is; the split dialog,
  the markets' bar and the hires open at 0, an arrow a creature or a lot each; an assembly's command
  names the part worn last (`assemble 0 2`: the neck's), where any of its parts' positions gives the
  same state: the script writes the window's.

## 6.56 M6's closure: the last three windows through the shared pass, the merge (M6 T8, 2026-12-22)

The Hill Fort (§6.41), the Altar (§6.43 to §6.45) and the view of the world (§6.47) were built beside
§6.50 to §6.54 and joined them at the merge. Nothing read, nothing recorded; the shapes *provisional*.
With them the "turn's time's close" that this file's older sections list as left is done everywhere.

- **Each is `Attended`** (§6.50): the turn's end, a kept message, a session's error and a frame that
  does not draw close it with its cancel, nothing sent. The Altar's moves of the hero's own artifacts,
  which go after its leave (§6.45), are lost then (MCL-Q238 (a)), never an artifact. The view of the
  world's session stands apart from the window (`world_play::Hosted` over `World`), so that a picture of
  it needs none; its close by the turn's end is told the loop as every close, the cast's points spent.
- **Drawn by `decoded::paint`** (§6.52), their own decoders gone.
- **A held popup** of the Hill Fort and the Altar ends at a left press or release too, its click dropped,
  and a key let go under it lets its button go without a click (0x602A40, §6.52). Their models' tests
  pinned the older rule (a left press under it did nothing) and were corrected. The Altar's OK boxes
  leave no key under a popup: a right press while a button is held shows none. The view of the world
  has no right press.
- **Their creature type's dialog steps** (`creature_type_dialog_create` 0x5F4210; `creature_steps::Clock::
  tick_type`, §6.54's clock over a `Modal`): opened by a left click it runs its own loop, one step each
  100 ms, under the default cursor with the frame its hover gives, and its status line names the item
  under the mouse (the Altar's was silent: `Open::moved` kept no memory for it). Held by the right button
  it stands. The town screen's bars step theirs by the same `show`. The descriptions a right press shows
  over it came at T9 (§6.49).
- **`tick` and `passed`** (with E24 M8 T8b, design-m8 §8.51): a view's `tick` also answers true once the
  game ended, since the view then plays its own end; a window over it must close all the same, so
  `Viewed::passed` asks the reader (`Reader::passed`), never `tick`.
- **`play/tests/hosted.rs`** runs its shared tests over thirteen windows (`WINDOWS`; the market and the
  view of the world have no popup), the purchases among them with the Hill Fort's upgrade and the
  Altar's sacrifice.
- **With E24 M7 T6e3 and T6e4** (`master`'s #1793): the town screen's market is M6's window with this
  section's shared parts (`decoded::paint`, `shut`, the cursor under a held box); the town boat's price is
  R5-5's (every resource of the rules' price tested), M7's reading of the same fault given up for it; a Castle
  Gate's jump asks the reach again by the close, as every hosted window's (§6.51), no count of its own.
- **An exchange names no garrison** (E12 T44): `Decision::Exchange` lost its index, `ArmyRef::
  MapGarrison` prints without one, a map garrison's slots are `m:<slot>` in a script.

**Three of the review list's questions** (the user, 2026-12-22), each in play alone (`Bugs::Fixed`), the
recordings the original's:

- **MCL-Q206 (b)**: `hero::Open::refresh` keeps the spell points' text across an artifact's move in the
  original's profile alone; play draws it with the primary skills, at a pick-up, a drop, a swap and a
  combination's yes.
- **MCL-Q207 (b)**: `meeting::Open::refresh` leaves no item as it was drawn in play, whichever button
  opened the portrait's hero screen; the selection, the frames and the status line as before.
- **MCL-Q200**: `creature::of` takes the profile: a stack of one, its count shown, in the singular; every
  larger one, a creature type's dialog (`of_type`), the hire dialog, the size words of the hints and
  questions and the Thieves' Guild's columns in the plural. The dialog the Guild holds over an own
  stack shows that stack's count, so it goes by it; the town screen's bars too (`map-client-sub2`'s).

**Played** on the merged code (2026-12-22, the release build of 1cba99ba5e, `h3play.py --drawn-cursor`, one
run each, the kept scripts; the map's frames read back exact and every frame made afresh the same in all):

| Game | Frames read back | Afresh | Commands | Final hash |
|---|---|---|---|---|
| `windows-game` (the whole game, 9 views) | 1 487 of 1 487 | 1 753 | 89 | 0x9cf370859270f2ae |
| `book-targets` | 258 of 258 | 301 | 5 | 0xab04595f86085d7d |
| `book-casts` | 205 of 205 | 251 | 7 | 0x518702ae63435df5 |
| `turn-ends` (three days run out) | 169 of 169 | 193 | 8 | 0x4ae062d425419036 |
| `visits` | 173 of 173 | 198 | 14 | 0x2bc37b94965978d9 |
| `gain` | 162 of 162 | 183 | 9 | 0x05ebf5965ae238da |
| `world` | 101 of 101 | 126 | 4 | 0xc30631f21a98187b |
| `shipyard` | 155 of 155 | 175 | 7 | 0x6d7e43006965410b |
| `altar` | 88 of 88 | 109 | 13 | 0xa26d410f5950048b |
| `meetings` | 71 of 71 | 79 | 5 | 0x3fa487c96ea21d19 |
| `meeting` | 62 of 62 | 72 | 4 | 0xadfad4d138d88c85 |
| `market` | 62 of 62 | 73 | 7 | 0xf3e2497cc27f8439 |
| `university` | 60 of 60 | 73 | 6 | 0xb36ea92c3317eb4d |
| `hero-screen` | 59 of 59 | 69 | 4 | 0x72507a9d6e83459d |
| `book` | 59 of 59 | 71 | 0 | 0x195b7502a4c643fa |
| `tavern` | 55 of 55 | 64 | 4 | 0x3171e0722929f3ce |
| `hero-artifacts` | 48 of 48 | 55 | 2 | 0xe5eb8d2257e2d34d |
| `garrison-exchange` | 48 of 48 | 59 | 4 | 0x1dfc1aa9abfe6066 |
| `hill-fort` | 38 of 38 | 45 | 5 | 0x4bceca77d4fd3497 |
| `black` | 37 of 37 | 45 | 4 | 0xbda6f9c89b18bc38 |
| `guild` | 36 of 36 | 44 | 4 | 0x1fc9c2b671119459 |

Every window game of M6's. **Three scripts changed:** `hero-screen`,
`hero-artifacts` and `world` lie on maps where Red has no town, so that since E24 M8 T8b play tells it
(GENRLTXT 7) once the window of the turn's first command closed: the box took their next inputs. Each
answers it now. The `expect` lines (§6.52) end eighteen of the twenty-one (not `shipyard`,
`book-casts` and `book-targets`): `hill-fort`, `altar`, `world`,
`gain`, `visits`, `hero-screen` and `hero-artifacts` have theirs from this run.

**Sounds:** none of its own.

## 6.57 The review list's windows made the original's (M6 T9, the windows, 2026-12-22)

The user accepted M6's review list only where a choice is the original's (2026-12-22 17:51), then restated
the policy (18:40): a known difference is built as the original's, or a stub, or an `MCL-Q` for a slip of
the original's own; at 19:11 he answered the milestone's questions, MCL-Q201 to Q211 among them. This
section holds the items 1, 2, 4, 6, 17, 18 (its second half), 23 and 26, built in play and in the
recordings' profile alike, and the answers that change play, where the recordings keep the original's
(`Bugs::Original`). `h3-map-client` and `h3-map-view`, no engine crate, no wire. Names and shapes
*provisional*.

- **A card's creature dialog steps its creature** (item 4). The hire dialog's press on its selected card runs
  the creature type's dialog by `creature_dialog_run` 0x5F47F0, whose procedure steps the creature at every
  frame deadline as the hero screen's does (0x5F4CFF to 0x5F500A; a war machine's by
  `dialog_war_machine_step`), the first time 100 ms after it opened: 0x5F47F3 sets the one
  `frame_deadline` 0x698998 anew. The cards stand meanwhile and go on from the deadline it left. Held by the
  right button it stands (`popup_run_held` 0x602A40 runs no procedure). The cursor is the default one from the
  hire dialog's opening (`mouse_set_cursor` (0, 0) at 0x550145), then as the creature dialog's hover sets it,
  kept after that one closed, since `recruit_dialog_proc` sets none. Ours: `recruit_play::Recruit` steps the
  dialog's creature on its own deadline; over the town screen on the screen's (`Screen::creature_ran`).
- **A purchase that leaves the hire open** (item 26; several creatures: a Golem Factory, a War Machine
  Factory) draws the map's **status window** at once and nothing else of the map: 0x550CDE
  `status_window_choose` (1, 1, 1), the hero's army after the purchase; the **resource bar** waits for the
  visit's end (`visit_and_update` 0x4AAAA0). **Recorded** (one run, not kept: `recruit_capture` of
  `recruit-golems` as it opens, then after Max and Recruit, the whole screens compared): outside the dialog
  only the status window's second army slot changed, (686, 473) to (717, 515), 780 pixels, and none of the
  bar. Ours: `Dialog::enlisted` tells the host the visitor's army and status, `Replay::enlist` shows them at
  that millisecond (`Hosted::enlisted`, so a loop started afresh shows the same).
- **Split's key** (item 6): the army dialog's and a garrison's exchange's Split has the hotkey D (scan code
  0x20: `garrison_dialog_create`'s `def_button_create` at 0x5CFF32); the meeting's Splits have none
  (`swap_screen_create`: only its OK has a key). The button goes down with the key and clicks at its release;
  disabled it takes none.
- **A held artifact changes nothing until it is dropped** (item 1, MCL-Q211 (b); the user, 2026-12-22: as
  the other behaviours that apply nothing until a held item is dropped). At **every** close with an artifact on
  the cursor it is where it was picked up, on the same hero, and nothing is sent: OK and Enter at the meeting,
  Exit and Dismiss's yes on the hero screen, the turn's time run out, a lost connection. The original's give it
  away: the hero screen's to the hero's first free position, else the backpack's end (`hero_screen_destroy`
  0x4E1550), the meeting's to the visitor, whoever wore it (`swap_manager_close` 0x5AED20); both stay so in
  the recordings' profile (`close-held`, the hero set's exits). Item 1 therefore stands as T8 built it (§6.50).
  Two closes did not agree and do now: the hero screen's own Exit gave it to the first free position, and the
  **Altar**'s Done and creatures' button put one taken from the backpack at its end (`Stage::put_back`: at its
  own place; a worn one went back already). The market and the Hill Fort hold nothing on the cursor. A drop
  whose combination is still asked as the time runs out is not made either. **After a swap** the displaced
  artifact is on the cursor and, for the game, in the place the dropped one came from, where the close leaves it
  (`MCL-Q286`).
- **The army dialog's portrait** (MCL-Q201 (b)) writes "View Hero" (TCOMMAND 13, the town screen's text) into
  the status line. **Its OK has none**, as the original shows: the text its code holds ready there is the town
  screen's Exit's (0x5D07D6 for id 0x7800: TCOMMAND 8, "Exit town"), untrue over this OK (0x7802) even were
  the id right. No text stays from the item before in play.
- **The meeting's frame, selection and line** (MCL-Q209 (b), Q210 (b)): in play the selection's frames are
  drawn again after a backpack arrow's click and a right press's yes, a carried artifact's pick-up resets the
  selection as a worn one's does, and the status line keeps its text after a press (the chat's empty edit not
  drawn over it). MCL-Q202, Q205 and Q208 stay as built, (a).
- **A worn artifact onto a combination the giver cannot take back** (item 17): `swap_worn_click` 0x5AF7E3 asks
  only whether the held artifact goes on (`hero_can_replace_artifact` 0x4E2840), then the position's artifact
  is on the cursor (0x5AF91C to 0x5AF951). The engine's one move sends that one back to the held one's
  position and refuses where it does not fit (`MoveError::CannotReturn`). Ours sends two moves: the
  combination to the end of its hero's backpack, else of the other's when that one is full, then the held
  artifact onto the position; the combination is on the cursor, off that place. Which positions take it so,
  and where the combination goes, the engine's read tells with the rest of the held artifact's
  (`h3_game::HeldLift`, the wire's `Held::lifts`, protocol v162, since the join with §6.61, `Read::lifts`, `Screen::lifts`),
  for the player's own hero alone: an ally's or a trade partner's gives nothing. A question waits with both moves. A move refused sends none after it. With 64 artifacts
  in both backpacks the combination stays in hand (§6.68). Within one hero the swap always fits back: the
  combination's other positions are the ones it frees.
- **A rumour's leading player** (item 23) is named as every text of the original names a player
  (`rumour_pick_special` 0x4CD263 to 0x4CD2CF, `player_display_name` 0x4BADB0's code): its typed name, or its
  colour's for none or "Player", the first letter upper-cased of either. `Session::names` gives a hot seat's
  typed names too now, not only a server's setup's. The upper case was missing for a typed name everywhere
  (`turn::seat_name`: the hand-over, the chat, the eliminations, the days left): read at 0x4C77EB, built.
- **An offered hero's held screen** (item 23) is the original's already: a hero in a tavern has no owner
  (+0x22 −1: `hero_construct` 0x4D8699, `hero_reset` 0x4D8838, `hero_leave_game` 0x4DA2B5; `hero_place`
  0x4D798C sets it at the hire), so `hero_morale` 0x4E39B0 and `hero_luck` 0x4E36C0 add no Grail building
  (0x4E3B6F), and its primary skills, morale and luck are its own with its skills', artifacts' and
  specialty's, as `tavern::facts` derives them. One case differs: a hero **dismissed** with a visit's morale
  or luck unspent keeps both bytes (+0x11A, +0x11B: only `battle_end` and `sim_battle_result` clear them), so
  its screen in the tavern and the hero hired again have them; the engine keeps none for a hero off the map
  (the user, 2026-12-22, MCL-Q285 (a): so it stays, a slip of the original's; `ADV-QUIRK-94`).
- **An ally's creatures' morale** (item 18's second half): the numbers were the original's already, since the
  engine sums an ally's met hero's facts with the Alliance's flag of all its owner's heroes
  (`hero_facts_of`); only the description's alignments took the flag from the hero met alone. Since §6.66
  the facts tell the flag itself (`HeroFacts::alliance`). The ally's own
  backpack stays as it is when the window's arrows turn it (the user, 2026-12-22).

**What the game refuses in M6's windows** (item 2). The list's example does not exist: a hero on a Tavern's
entrance hides the Tavern, a step there meets or fights that hero, and its own revisit visits nothing, in the
original (`visit_object`'s case 95 skips a visitor on that tile) and in the engine (ADV-OBJ, GAM-DEC-010).
Gone through window by window against the original's code, **no press a player can make ends in a refusal of the
engine's that the original answers and ours does not**:

| Window | What cannot be done | The original's, and ours |
|---|---|---|
| Army dialog, garrison, meeting | the hero's last stack given away, a stack onto another's | no mode at the hover, the press nothing |
| Split dialogs | an amount past a bound | the bar and the edit stop at it (MCL-Q202 (a)) |
| Creature dialog | dismissing the hero's last stack | no Dismiss button |
| Hero screen, meeting | an artifact where it does not go; a full backpack; a war machine carried | the position dark, the press nothing; GENRLTXT 153, 154 in a box |
| Hire | no slot free; too little money; none left | its box; the most 0 and Recruit disabled |
| University, Hill Fort, Altar, markets | what is known, too dear or not for sale | the item's box or its button disabled |
| Tavern | no money, eight heroes | Recruit disabled, its hint |

`play/tests/hosted.rs`'s `no_input_of_a_window_is_refused_by_the_engine` holds it: 43 states of the windows'
recordings, each given 1 000 inputs drawn by a seed (clicks, right presses, Shift's clicks, keys), none refused.
Two presses the engine answers otherwise are the user's own answers: a **Black Market's purchase without room**
leaves the window as it was (MCL-Q227 (a): the original takes the price and loses the artifact), a **war machine
with 64 artifacts carried** is bought (MCL-Q203 (a)). Another pack's pair without a price trades nothing.

**The descriptions over a creature type's dialog** (`MCL-STUB-126`, the coordinator's addition after the items):
a right press over the dialog that runs over the hire dialog, the Hill Fort and the Altar; built, recorded and
told in §6.49, where the army dialog's stands.

**Tests:** `h3-map-view`'s `tests/army.rs`, `army_open.rs`, `meeting.rs` (the original's rules pinned in
`Bugs::Original`, play's in `play_keeps_the_frames_and_the_status_line_…`), `altar.rs`, `creature.rs`,
`tavern.rs`, `timeline/tests/hosted.rs`; `play/tests/hosted.rs` (`an_artifact_held_as_a_window_closes_stays_…`,
`a_worn_artifact_goes_onto_a_combination_…`, `a_hire_that_leaves_its_dialog_open_…`, `a_card_s_creature_dialog_…`,
`no_input_of_a_window_is_refused_…`). **Recorded:** the army set's `split-key`, `split-key-none`, the meeting set's
`lifted-*` on `meeting-swap`. **Games:** `factory`, `garrison-exchange`, `meeting`, `turn-ends`
(`clients/map/games/*.window.txt`).

**Sounds:** none new: D presses Split with the buttons' sample, as its click.

## 6.58 The review list's casts, the book's page turns, V (M6 T9, 2026-12-22)

The user read M6's review list on 2026-12-22 (17:51) and took each entry only where it is identical to the
original (18:40: exceptions for its slips, security and the like alone, each asked); this section is the
spell book's, the casts' and the view of the world's part (entries 11 to 15 and 20). *Provisional* is the
inner structure alone.

**The casts' wait for their sound (entry 12).** `wait_for_sample` 0x59A4C0 with −1 stands in seven places,
each on the handle `play_sound_file` 0x59A470 gave as the cast played its sound (the spell table's +0x4):

| Cast | Its sound starts | The wait stands |
|---|---|---|
| Fly 0x41C788, Water Walk 0x41C83A, Disguise 0x41C66D | at the book's close | after the level and the cost (the hero list's slot drawn) |
| Visions 0x41C5BC | at the book's close, before its box | after the box and the cost |
| Summon Boat 0x41CD17 | as the new boat's box starts to dissolve | after that dissolve and the view's step (`view_show_step`), before the cost |
| Scuttle Boat 0x41D001 | as the boat's box starts to dissolve | after the dissolve, before the cost |
| Town Portal, Dimension Door 0x41DC66 (`hero_relocate`) | before `path_cancel` | after the dissolve, before the ambient sounds, the music, the minimap, the mouse-over, the points and the cost |

- **The wait:** at most 4 000 ms from there, while the handle plays (`AIL_sample_status` 4): `pump_messages`
  (the input goes into the queue) and `adventure_tick` (the mouse poll: the cursor drawn where the mouse
  is; the palettes' clock). No view is drawn and no object steps; the turn's time running out shows only
  after it. Then the sample is ended and the rest of the cast runs, the messages kept taken in order.
- **None without a sample:** no driver, or Sound Volume 0 (`play_sample` 0x59A210), so the silent
  recordings end where they did. A refusal's or a failed draw's box plays none.
- **The focus lost** (`sound_focus_lost` 0x599C40) stops the sample (AIL_stop_sample), so the wait's loop
  leaves at once and what is left of the sound is cut (AIL_end_sample); lost and regained before the wait,
  the sound plays on that much later.
- **View Earth and View Air** play `view.wav` through `play_sound_async` and never wait for it.
- **Recorded** (`cast-fly-sound`, `cast-visions-sound`, `cast-portal-sound`, `cast-scuttle-sound`,
  `cast-boat-sound`: sound runs on the virtual clock, each twice, every frame exact): the end 1 251 ms after
  Fly's click, a click made at 900 handled there; Visions' box closed at 560 and the wait to 1 781; the
  landing's to 2 562; Scuttle Boat's to 2 018; Summon Boat's from its arrival's sound at 564 to 1 764. The
  boats' dissolves differ from run to run in their random pixels alone, as the silent ones'.
- **What the sound runs showed besides** (the silent ones hide it, everything falling into one
  millisecond), each built: the status window's number of spell points stands until the end
  (`status_window_choose` alone draws it); of the view without the sunk boat only its box shows until then,
  the lake about it at its old colours; of a landing the minimap stands; and the mouse over the map after a
  box sets the adventure cursor's **type** too, not its frame alone (`Loop::map_cursor`: a comparison's fault,
  play sets it at the box's close, MCL-Q217 (b)).
- **Ours** (`timeline::sounding`): `Cast::sample`, the length of the spell's sound (`casts::sound` names
  it) as the host plays it; `Loop::spell_sound` keeps its end, `Loop::wait_sample` holds the loop there
  (`Sounding`: the actions queued, the mouse's point read at once) and runs the cast's end after it;
  `Hosted::focus` has the focus's changes, `Cue::EffectEnd` cuts the sound (`audio::Player`). A sound
  run gives it the installation's lengths (`paint`), play its player's own decoded clips (`window`'s
  `waited`): none muted, without a device, at the host's Sound Volume 0 or with the waits off (§6.62).
- **On Windows too** (MCL-Q289, settled 2026-12-22): the game's own `MSS32.DLL`, run without the harness's hooks on a
  device that plays in real time, reports `FlySpell.wav` playing for 1 302 ms (its length 1 251) and `NewWeek.wav`
  for 5 806 (5 758); `clients/capture/README.md`, "The sound library alone". The user's PC did not wait after a
  hot seat's cover (MCL-Q89): he plays with the HD mod, whose sounds run in a thread of their own (its site).
  The wait is play's default and a setting of the player's program turns it off (§6.62).

**The page turns (entry 11).** With "Animate SpellBook" (0x698788, on by default; the system options' and the
combat options' box) `spell_book_proc` 0x59D040 plays a clip through `video_play_fullscreen` 0x5972D0
before each turn: the clip table's 0x24 `PgTrnLft` for the previous page and the combat bookmark, 0x25
`PgTrnRgh` for the next page, every tab (by the mouse or the keys) and the adventure bookmark. Smacker
clips of `Video.vid` (592 × 544, nine frames of 66.66 ms, no sound) at (13, 14) from the dialog's corner.

- **The time:** `SmackWait` lets the first frame through a frame's time after the clip opened, so the old
  page stands alone for 67 ms; the clip closes as its ninth frame is decoded, which is never seen: the new
  page is drawn at once, 600 ms after the press (at the harness's 10-ms steps 630). Around the clip and
  under it the old page stays, its hint too.
- **The input:** the queue emptied at its start; a key down but F4, a left or a right press stops the clip
  and is gone, the new page at once; the mouse's moves are gone too (the hint is the old one until the
  next move or the release after a press). The mouse is hidden. A clip that does not open plays nothing.
- **In the battle** (built 2026-12-28 by the client lane, `MCL-STUB-96` lifted; synthetic data alone, never yet
  seen with the original's files): the window draws for a time of its clock, so the clip is read as a function
  of it (`h3_view::page_turn::Clip::at`, `Turning`, the even pace), its frames decoded from the installation's
  `Video.vid` at the first turn that way; the setting is the combat options' box, read at each turn.
- **Ours:** `h3_ui::book` names each turn's clip (`Turn`, `Open::turned`) and changes nothing else.
  `h3_view::page_turn` (`h3_map_view`'s until 2026-12-28) has
  the clip's header, its time (the DLL's own drift in the comparisons, its even pace in play:
  `h3_view::shell::start::smack_wait`, CLT-Q129 (b)) and its frames' pictures as the shell's Smacker clips
  (E27 design §10); `book::Book` shows the book as it was with the frame over it while one plays
  (`Turning`), for the cast button's and the hero screen's book alike. Play reads the two clips once
  (`crate::page_turn`, `Session::read_page_turns`) from the installation's `Video.vid` and gives them while
  the host's setting is on; without the host's settings (`h3-map-view play`) they play.
- **Recorded** (`clients/map/book/set.toml`'s ten `turn-*`, each twice, no pixel differing): before the first
  frame, three frames and the end of the combat bookmark's clip, a tab's middle and end, the previous page's,
  and a clip stopped by a press and by a key.

**After a jump, whether the hero may still move (entry 15).** `hero_can_move` 0x4E5F30: the points left at
least `cheapest_step_from` 0x4B1880 (the straight step from the hero's tile priced against itself: its
road's cost, else 100, on Cursed Ground the terrain's; the hero's Fly and Water Walk levels or the boat's),
nothing about it tested. The engine tells it since §6.66 (ADV-MOV-018). **Scuttle Boat's pointer** over the sunk boat,
the other half of that entry, is a slip the user has fixed in play (MCL-Q290 (b), §6.27).

**The casts refused without a box (entry 13).** None that a player can reach in the `faithful` profile
differs from the original:

| The engine's refusal | Where a player meets it | The original there |
|---|---|---|
| `SpellPoints` | never at a cast: the book's press refuses first (`hero_spell_cost`, the engine's cost), and nothing spends points between the book and the target | the same test there alone, GENRLTXT 207; none at the target |
| `Unknown`, `NotOnMap`, `NotYourHero`, `Target` | never: the book lists the engine's spells of the selected hero, and play sends a target where the ruleset has one | — |
| Fly's, Water Walk's `AlreadyOn` | a second cast, or the artifact worn | nothing at all, free (`cast-fly-wings`): the same |
| `NotHigher` | `strict-fixed`'s in that state | nothing at all: mapped to it now (before, the book's close with no spell) |
| `NotFree`, `NoBoat`, `OutOfWindow`, `WrongKind`, `NotDestination`, Town Portal's `Occupied` from Advanced | never: the dialog's cursor and the list hold the engine's targets alone | the cursor stays the arrow, the click does nothing; the town is not listed |
| the host's own words (the turn over) | the turn's time runs out | the dialog closes with its cancel (§6.50) |

Town Portal's list closes with nothing where a destination is none of the view's towns: unreachable too, a
team's explored tiles are one layer and a Cover of Darkness is followed by `reveal_owned`.

**V, the plain view of the world (entry 20).** `adventure_key_down` 0x409340: at the key's down
`view_world_run` with no spell and no mastery, before any test of a hero, a turn or the hero's points; no
sound (`view.wav` is the spells'). The window is §6.46's with no reveal: the player's own explored map. Its
close is View Earth's with nothing spent. Built: `Action::World`, the map's key `view-world` (V, a player's
key file can change it), `Loop::world_asked` and `close_world`, its close given as `Cast::world`; on another
player's turn in a server's view it opens too, leaving that turn's panel. The adventure
options' first button waits for that dialog (`MCL-STUB-7`).

**A right press on the map, with and without Visions (entry 14).** The wire tells all of it, so it is built:
the monsters' and the heroes' popups, on any player's turn.

- **The press** (`tile_click_path` 0x40A5D0's right branch, 0x40A703 to 0x40A85C; no test of the turn): the
  tile under the mouse as the last move gave it. At the view's middle cell (9, 8) with the hero lifted, on
  its own player's turn, that hero; else by the tile's class 34 the hero, 54 the monster; 33, 98 and every
  other class, and a tile not explored, the popups of E24 L3 (design-last §9.30, §9.31).
- **Held** (`dialog_show_held` 0x530D30, `popup_run_held` 0x602A40): the mouse hidden, the tick alone (the
  palettes' clock), until the right button's release or the left's press or release, which does nothing
  more; every other message dropped. The map's redraws due meanwhile run at its end.
- **Its place:** its middle on (32 × the cell's column, 32 × its row), the cell's corner without the view's
  (8, 8), kept on the screen (0x4166F6, 0x417378).
- **A monster** (`monster_popup` 0x417150, `monster_quick_view_create` 0x52F8C0, both whole): 256 × 256 with
  the message box's frame in its own colours, the creature's portrait (`TwCrPort.def`) and one line: the size
  word and **the plural, always**. When the *selected* hero sees by Visions (the day's level or a Rogue) and
  its reach holds the tile, the line is the count and the name, **the singular for one** (from 1 000 the
  thousands and "k"), and a second line tells its answer: join (GENRLTXT 244), join for the price (245), flee
  (246), fight (247). It is the user's rule (MCL-Q200) word for word. No hint, cursor or question reads
  Visions: the four popups are its only callers.
- **A hero** (`hero_popup` 0x416590): the quick view in its owner's colours. Level 1, another team's: the
  portrait, the name and the stacks with their size words. Level 2, for the viewer's team, or by the
  Advanced Visions of *any* own hero whose reach holds it: the counts, the primary skills, the spell
  points, morale and luck too. Under Disguise its owner sees it as its foes do (0x52EF5C asks no viewer,
  A-72): built, in the hero screen's list and the town screen's portraits too (**MCL-Q291**); at Expert its
  faction's best creature, by the owner's own faction, which its view tells since §6.66.
- **Ours:** `h3_map_view::popup` (what each shows and where), `timeline::popups` (the press, the box held:
  `Told::Popup`), a comparison's `[[popup]]` tables; in play `Loop::popup_asked`, laid out by
  `crate::popup_play` from the engine's view: `GameQuery::Monster { hero, at }` (v144) for the count and the
  answer, `HeroInfo::quick` (v146) for another's hero, its level, stacks and Disguise applied. Over a server
  the map stands still with the mouse hidden until the answer came.
- **In a network game** the original closes the popup at another machine's message (0x602AE5 to 0x602B17);
  play closes it on another player's turn at a message the session kept (`Hosted::kept`), as every box.
- **Recorded** (`popup-map`, `popup-visions`, each twice, every frame exact): one Pikeman as "a few" with the
  plural, held while the mouse moves away; 1200 Peasants ended by a left press; Blue's hero with the short
  size words (form 0 of `creature_quantity_word`, `map.popup.word.<n>`: not a monster's); an own hero under
  Advanced Disguise; the selected hero at the middle. Under Visions the four answers (join, join for 300,
  fight, flee) and Blue's hero whole. At the popup's end the mouse is looked at again where it is.

**Sounds:** the casts' own, their rows set (`docs/exe/sounds.toml`), the ocean's loop started again by the
lift as the book opens (`hero_select` 0x4180FF: compared since T9); the page turns, V and the popups none.

## 6.59 M6's review list: what was never compared with the original (M6 T9, 2026-12-22)

The user accepted the review list's items only where they are the original's (2026-12-22 17:51, again
18:40). This part settles the ones no recording had shown: each by a recording, by the code where none
can show it, and ours made the same. *Provisional* are the names and shapes alone.

**No window fades (item 5).** Recorded on the running clock, a screen kept at every millisecond that
changed it (the spell book, the hero screen, the army dialog, the meeting) or at every input, the
millisecond after it and every redraw (the hire, the University, the market, the Hill Fort, the Altar,
a map's Tavern): each window shows whole in the millisecond of the input that opens it and is gone
whole in the one that closes it, the map drawn again under it at once; the next change is the view's
redraw 180 ms after the close. The book closes at Escape's press, the others at their button's
release. By the code the fade is `window_manager_state` 0x602C50's and `modal_loop` 0x602520's third
argument (0x6025AF): of the map's windows only the puzzle map (from the view of the world), the kingdom
overview and a town's screen call the first, and every `dialog_run_modal` 0x5FF460 of M6's passes 0.
Ours was the same.

**A held box's end (item 3).** Recorded over the hero screen (`popup_run_held` 0x602A40): a box held by
the right button is gone at the left button's press, 100 ms before the right's release, which then does
nothing. With a button held down by the mouse a right press shows no box (the button only comes up,
the pointer off it). A key let go under a held box leaves its button drawn pressed until the next press:
the original's slip, ours lets it go without a click by the user's answer CLT-Q39 (b).

**The Scholar's box (item 16)** was wrong in one thing: **each list tells its highest level first**, then
by name (`spells_sort` 0x4AFCB0's test takes the greater level, 0x4AFD4F's `setg`; §6.54 read it the
other way round, so the pictured four and three were the lowest). Recorded between two own heroes, as
scripted games: `game-scholar` (the visitor tells: three learned, three taught, all six pictured) and
`game-scholar-many` (the visited hero's Expert Scholar tells: six and five in the text, four and three
pictured).

**The map's kind (items 27 and 28, `MCL-STUB-137`): every map is played by SoD's version.** Ours took the
older hero screen, meeting and Altar (another background, four miscellaneous places, no combination's
question) on a map of The Restoration of Erathia or Armageddon's Blade, by its file's version. The
original does not: `map_kind` (game +0x1F698) comes from the scenario dialog's version, which the
players' editions give and the map's format never lowers (`new_game_start` 0x58C570, `new_game_heroes`
0x4BFF09; E08-trades' E14-14, E08-rewards' E7-7), so it is 2 in every single scenario and hot seat of
this build; only an RoE's or AB's campaign has 0 or 1 (0x4BFF24), and no client plays one. Recorded: an
AB map's hero screen with the fifth place and its set's part's question, 48 418 pixels off ours. Now
`window::Session::sod` is true for every game, the hosts' tests of it wait for the campaigns, the
server lane's request for the map's kind is withdrawn and the stub gone. **The four elementals** of an RoE
map therefore stand on the Conflux's frame, as ours drew them: the review list was wrong there.

**A spell's number (found under item 16).** The Scholar's box told Blind as Forgetfulness: ours named and
pictured a spell by the engine's handle as the original's number, which holds for the first 57 alone.
Titan's Lightning Bolt (57) is SoD's pack's, loaded after the base game's, so in play every window was one
off from Counterstrike (58) to the Air Elemental (69): the spell book, a Spell Scroll's box and hint (the
hero screen, the meeting, the markets, the Altar), a Shrine's hint, a visit's and an event's box of spells
learned, the Scholar's box and a town's Mage Guild. No recording held a spell above 54, so none showed it.
`h3_map_view::spells::number` gives the original's number, as `engine::Creatures` the creatures'; every
one of these reads it (the battle's client always did, `spell_original`).

**A hero dismissed (item 8).** Recorded (`dismiss`) from the selected hero's screen: at its close at once
the list without the hero, the date's window and an empty status bar; the hero alone dissolves off the map
in eight steps of 65 ms, the view's palettes going on; at the end the minimap without it and the hint of
the item under the mouse. Ours differed in two things, both made so:
- the status bar went on naming the hero that had left while it dissolved: empty now, then MCL-Q22 (b)'s
  hint of the mouse's item, over the view the tile's as it is without the hero;
- the hero dissolved as it stood. `hero_leave_game` 0x4D9EC0 first lifts the selected hero and centres the
  view on it (`mobilize_hero` 0x4D9FD9 with 0, 0, 1) and clears its shown path (`path_cancel` 0x4D9FE7),
  and the view draws a lifted hero once more at half strength (pass 9), which drops each channel's low bit
  (`Loop::dismissed`). So with another hero dismissed from the screen's list the view centres on the
  selected one.

In play against the recording (`dismiss.window.txt`, `h3play.py against`): 0 pixels differing in the whole
frame at each of the eleven moments in the second after the close.

**A hero hired on the map (item 22).** Recorded (`tavern-hire`): with the Tavern's window gone the new hero
stands on the Tavern's entrance facing right at once (no dissolve), the visitor below it turned to it and
still selected, the new hero's row in the list, the minimap, the gold, the hero buttons. Ours was the same
(`hire.window.txt` with the seed that offers the recording's Darkstorn): 0 pixels differing in the whole
frame once the flags' and the smoke's phases meet. The original's status bar stays empty there until the
mouse moves, its slip that MCL-Q22 (b) mends in play.

**The Tavern's film (item 24).** It stands under the Thieves' Guild (whose window is modal) and under a hero
held by the right button; at the return its next frame shows at once and the rest follow a period apart.
Recorded for the guild now (`tavern guild`, ten frames), for the held hero before (`popup`). Ours was the
same.

**A random dwelling (item 27).** `random_dwellings_resolve` 0x502B60 gives it the game's template of the
dwelling it became before the map's objects are placed, so it has that template's one entrance and no other
of the file's: ours read the file's. Made so for a view's start and a later sight alike
(`ToldArt::resolve`). **A record's Shipyard (item 27):** the original plays no records back; ours now shows
the dialog with the record's answer, as every other question of a record, where it told the flag alone.

**Town Portal (item 28).** Every town visited: the town list opens empty, its OK disabled, closed by Escape
or Cancel (`cast-portal-list-none`): ours was the same. To the other level (`cast-portal-below`): the
underground's button turns at once and the minimap stays the old level's until the view has dissolved into
the landing; ours showed the new level's minimap from the start, made so (`Painter::old_minimap`).

**A held box in a town (item 3).** The town screen's own held boxes, its hall's and its bars' went only with
the right button; the original's one loop ends each at the left button's press: so now
(`town_play::Hosted::holds_box`).

**A press let go over another item (item 28).** Neither acts. The status line of the hero screen then names
the item the mouse is over (`press-over-another`: Tight let go over Tactics); ours kept the pressed
button's, made so. The same rule holds for its click (`tactics-off`). Why the original looks again there
E24 M7 T9 read (design-m7 §7.89): the game takes the mouse's capture at each button down and lets it go at
each up (`input_mouse_message` 0x4EC290, `ReleaseCapture` 0x4EC359), and Windows then gives it a move.
The meeting's line, a stack's press let go over a slot and an artifact's over a place were the same.

**Were the same (item 28), each recorded:** bad morale's and bad luck's boxes and the bad morale's hint
(`box-morale-bad`, `box-luck-bad`, `hover-morale-bad`), a Spell Scroll's box (`box-scroll-held`), an
anti-magic garrison's dialog (`garrison-magic`), a University's visitor with eight skills (`skilled`,
`skilled-click`: every skill's button disabled), a map of RoE's or AB's hero screen, meeting and Altar
(`roe`, `ab` of each).

**The harness:** a sequence's `offers` (the engine's Tavern offers written into the original's), a hero
screen's and a meeting's `press` and `release` apart, a hero's `step` before its screen, a Tavern's shot
of the guild over it, no frame check for a sequence the viewer does not draw; `h3play.py run --frames`,
`--seed` and `--bugs`, `against` with `close` (`clients/capture/README.md`, "Play against a recording").

**Not recorded, still:** a random dwelling's entrance and a record's Shipyard in play (by the code and a
test each); Town Portal to an ally's town; Dimension Door from a boat.

**Sounds:** none new.

## 6.60 A third hero from the meeting; resources sent in a network game (M6 T9, 2026-12-22)

The review list's items 10 and 25, made the original's by the user's policy of 2026-12-22 (18:40; MCL-Q214,
a team-mate's things taken in a hot seat, he answered (a) at 19:11: not built, exploitable). `cross-lane` with his consent (the adventure lane's `h3-game`, the server lane's wire). The
network meeting is §6.61.

**A hero the open decision does not hold** (item 10; it replaces §6.54's "A hero the open decision does
not hold"). Read again for this: `hero_screen_proc`'s kingdom case 0x4DE358 to 0x4DE3D1 tests a selection
and a held artifact alone, sets the screen's hero (0x698B20) to the row's and refreshes; every case after
it works on that hero, whatever opened the screen (`hero_screen_show`'s callers: the map, the army
dialog's and the town's bars 0x5D4EBF, the meeting's portraits 0x5B00DB). Only Dismiss is kept off
(`hero_screen_no_dismiss` 0x698A90, passed by all but the map).

- **The engine** (GAM-MAN-001, -002, GAM-DEC-003, -004, -009 amended; `Together::admits`,
  `admits_heroes`): beside an open meeting, army dialog or garrison's exchange a command on **one** hero
  takes any of the player's, as without a decision (its army's moves, splits and dismissals of a stack,
  the formation, the tactics flag, an artifact's move, an assembly, a disassembly, a specialist's
  upgrade); between two armies or two heroes only what the decision holds together, as before; the
  hero's own dismissal never (`DecisionOpen`, GAM-MAN-003). The listing gives such a hero what it gives
  without a decision. A hero not the player's is `NotYourHero` there now, no more `DecisionOpen`.
- **The client:** `hero::managed` and its limit are gone; a hero screen shows as on another player's
  turn on another player's turn alone.
- **Tests:** `h3-game`'s `a_hero_the_open_decision_does_not_hold_is_managed_as_without_one` (a meeting, an
  ally's, an army dialog), its twin in `garrisons.rs`, the specialist's in `specialty.rs`;
  `play/tests/hosted.rs`' `a_hero_the_meeting_does_not_hold_takes_its_changes_there`.

**Resources sent in a network game** (item 25; read: `market_transfer_proc` 0x5ED550 from 0x5ED610,
`network_message`'s 1074 at 0x40637A, `network_gift_received` 0x406BF0, `town_network_gift_received`
0x5C66B0, `ai_ally_resource_share` 0x429110 from 0x4293B9, `network_gift_asked` 0x406A20).

- **What is sent:** the Trading Post's transfer adds the amount to its own copy of the receiver's treasury
  and then, **in a network game alone** and to a receiver a human (either flag, `player_is_human`), sends
  that player's machine message **1074**: the giver's colour (+0x14), the resource (+0x18), the amount
  (+0x1C). In a hot seat, and to a computer, nothing: the receiver only finds its treasury fuller.
- **When it is seen: at once**, whoever's turn it is and whatever is open: 1074 is none of the messages a
  dialog keeps (design-m8 §8.25), so the listener's handler shows its box over the map or over the dialog
  that runs. Over the exchange screen (its own listener knows no 1074) it is dropped, its amount with it.
- **The box** (`message_box_pictures` 0x4F7690, x and y -1, centred): GENRLTXT 359 with the giver's name (a
  computer's its colour's), one picture, the resource with the amount; it closes by itself after
  **15 000 ms** (0x3A98), in a timed game or not. **After** it closes the amount goes to the treasury and
  the resource bar is drawn again (the town screen's too: its own handler, 0x5C66B0). No sound of its own.
- **A computer's gift** to a human ally (its turn's middle, CPU-TWN-015) is told in every game: on this
  machine (both flags, so any hot seat's human) one box with every resource it gives at a time, no
  timeout; to another machine 1074 for each resource. Its **requests** (a share below 0: 1075, GENRLTXT
  360, or 361 for several, 15 s where a turn timer runs) are built since E24 L5b: E24-design-last.md §9.117.
- **The engine** (`cross-lane`; ADV-MKT-004 amended, protocol v161): `ResourceSent { player, from,
  resource, amount }` after the gain, to the receiver alone. Before, nothing named the giver.
- **The client:** `h3_map_view::ending`'s `Fact::Sent`, its box by `Words::fact`, `Words::boxes` for who is
  told what: over a server each resource its own box, closed by itself after `GIFT_MS`; on one machine a
  computer's gift alone, its resources in one box until the OK. Shown by the window's pass as the
  eliminations are (`leaving::view`), on the viewer's own turn and as it waits.
- **Over an open window** (`MCL-STUB-151` lifted, 2026-12-23): the gift's box and another player's end's (1018,
  5 s) open at once over a hosted window, the town screen and the system options
  (`crate::dialogs::over::Over`, `Session::told_over`), whatever walks the map still has to show.
  - **One at a time:** `message_box_proc` reads the network only without a deadline (0x4F0944), and these
    boxes have one. So the next waits for the first's close, and so does a kept message that closes the
    window (the viewer's turn, a battle, the end).
  - **The window under it stands still**, the mouse shown as over any box; a popup held as the box came
    stays under it until its button is let go. While a button is held down the box waits for its release
    (`def_button_message`'s own loop reads no network).
  - **The resource bar** takes the amount at the box's close: the map's (`HostBox::adds`, on another
    player's turn; the viewer's own turn begins with it) and the town screen's (its facts read again).
- **Ours differs:** (1) over the exchange screen, whose listener frees both messages, the amount or the
  elimination lost: told once it closed (a slip). (2) The deadline is one for all boxes (0x697784), so a
  message box **of the window's own** under a gift's closes by itself, unanswered, up to 15 s later when the
  gift's was closed by its OK: ours stays (a slip, MCL-Q258). (3) A notice of ours in place of a screen
  not built holds a box until its OK; it goes with those screens.
- **Tests:** `h3-game`'s `a_transfer_gives_another_player_the_amount_one_to_one`, the random games' check of
  each trade (`h3-map`, `play/trades.rs`), the wire's; `tests/ending.rs`' `what_a_player_sent_is_told_by_
  who_sent_it_and_where_the_game_is_played`, `play/tests/end.rs`' `resources_sent_are_told_the_receiver_
  as_it_waits_over_a_server`; over a window `dialogs/tests.rs`' `a_box_told_over_a_dialog_takes_its_input_
  and_holds_what_closes_it`, `play/tests/over.rs` (two gifts over the town screen over a server). Not
  recorded (no network game under Wine).

**Sounds:** none of their own.

## 6.61 The network meeting (M6 T9, read 2026-12-22)

The review list's item 19 (the user, 2026-12-22: "build as the original"; 19:11: each player moves and
gives **his own** hero's things only, on his own machine; no exploit). Read whole for it:
`meeting_exchange_screen` 0x4AADF0, `swap_manager_create` 0x5AE500, `swap_manager_open` 0x5AE750's end
(0x5AEA86), `swap_network_message` 0x5AEB00, `swap_network_sync` 0x5AFBF0, `swap_trade_show` 0x5AE430,
`swap_button_click` 0x5B10D0, `swap_manager_proc` 0x5AFDF0's head and end (0x5AFE05 to 0x5AFFC8, 0x5B06C1
to 0x5B0748), `swap_manager_close` 0x5AED20, `network_message`'s 1064 (0x4062A0), the four owner tests
again, the chat edit's vtable 0x642350 with `swap_chat_send` 0x5AE370, `turn_timer_expired` 0x557AA0.
Nothing recorded (no network game runs under Wine).

### What the original does

- **When:** a network game, the player in turn this machine's human (both flags), the visited hero's
  owner another human (either flag: `player_id_is_human`), another colour. Then the visitor's machine
  sends **1064** with both heroes' whole records to the visited's owner and opens its own exchange screen.
  A **computer's hero**, or a dropped player's (the computer's at once, design-m8 §8.49): no message, the
  screen of §6.19 on the one machine.
- **The other machine:** its map or town listener copies both records into its game and opens the same
  screen (the visitor on the left on both), or keeps the message while a dialog or the town screen runs,
  which closes that (design-m8 §8.25, §8.28), and opens it then. So the visited hero's owner needs do
  nothing: the screen comes up in the visitor's turn. `adventure_full_update` after its close.
- **Who acts** (the manager's +0x5D, "this machine acts"; +0x5C "a trade of two humans"): **the visitor's
  player at the opening**. The two big arrows between the armies show who, on both screens:
  `trarrowr.pcx` (from the visitor to the visited) while the visitor's player acts, `trarrowl.pcx` while
  the visited's does. **The button 302** (`trrecb.def` at (351, 189), 98 × 48, no hotkey, no hint, no
  right-press text) is enabled on the acting machine alone: its click takes the action from this machine
  and gives it to the other (message **1070**), which may give it back the same way, any number of times.
  **It is a turn within the meeting, no consent**: neither player lets the other touch his hero, and
  nothing waits for a yes; every move counts at once.
- **What the acting player may do:** the owner tests of §6.19 with +0x5D before them (0x5AF374, 0x5AF529,
  0x5AF763, 0x5AF8F8, 0x5AFA40, 0x5B0E94): only his own hero's stacks are selected and only its artifacts
  picked up, so he gives and never takes, as with a computer ally. But an army's second click also asks
  that the selected hero's owner is the player **in turn** (0x5AF46C, `current_player`): **the visited
  hero's player, given the action, gives artifacts and cannot move a stack at all**, not even within his
  own army (selected, nothing happens; the selected stack's dialog opens with Upgrade and Dismiss
  disabled, `creature_dialog_run`). A slip, the user says (MCL-Q256 (b)): ours lets him. A portrait opens the own hero's screen for the acting player
  alone (0x5B00C4); the visited's shows as on another player's turn (design-m8 §8.25).
- **What the other may do meanwhile:** look (the boxes, the held dialogs, his worn combinations' question:
  its yes changes his machine's copy alone), turn either backpack by its arrows (his own copy), chat, OK.
- **What each sees:** after **every press** of the acting machine (a portrait's hero screen at its close,
  each backpack arrow) `swap_network_sync` sends both whole records (**1066**); the other copies them over
  its own and draws the backpacks and the screen again. So each move shows at once, an artifact on the
  acting player's cursor as gone from where it was, and a backpack turned by the acting player turns on
  the other's screen and in the ally's hero itself.
- **The chat** in every game (the edit 300 and the text 301 exist always): Tab opens the edit over the
  status line as on the map, the same keys and whispers (design-m8 §8.29) without the single game's
  codes (0x5AE370: `chat_send` alone); the screen chat's lines show in the text (325, 250, 148 × 306),
  bottom up, up to 20, 20 s each, between the two armies; the hover writes nothing while the edit is open.
- **OK** (30720, Enter): the visitor's player's sends **1065** and closes; the other's screen then ends
  by it (kept while a dialog of its own is open, which it closes). **The other player's OK closes his own
  screen alone, nothing sent** (0x5B12E1: the player in turn is not this machine's): the visitor's stays
  open and, had the other the action, without it for good: only OK is left there (ours gives the action
  back first: MCL-Q257 (b)).
- **An artifact on the cursor at the close** goes to the visitor on the machine it is on (§6.18). The other
  machine's copy never gets it: held by the visited's player as the visitor's OK comes, or passed over
  with the button while held, it is lost from the game or doubled (the records of one machine written
  over the other's). A slip that corrupts the state (ours: back to where it was picked up).
- **The turn's time** is the visitor's player's and runs on whoever acts; at its end his machine (the
  player in turn's alone, 0x557AAE) sends 1065 and leaves, no box over it but the expiry's after.
- **A lost connection** (1014): the other hero's owner dropped, the screen ends on this machine as by OK
  (the visitor's machine sends 1065 first); another player's drop only its chat line.
- **Bugs besides:** 1070 handled under an open dialog draws the whole screen over it; a combination
  assembled by the player who does not act stays on his machine.


### Ours

- **The engine** (GAM-TEM-005; `h3-game`'s `state/trade.rs`): `GameState::networked`, the host's word on
  a game of connections (a server's; hashed only with allies, so no other game's hash moves), makes the
  meeting of two humans' heroes a trade. The meeting stays the visitor's owner's decision; both see the
  trade and each other's hero whole. `Manage` is taken of the player that acts alone (`NotActing`),
  whosever turn it is, and of the visited hero's player only its met hero's stacks and artifacts, by the
  visitor's player's rule (MCL-Q256 (b)); `Pass` hands the action over; nobody takes from the other's hero
  (GAM-TEM-003). What the acting player changes of its own hero is told to the other too. A seat given to
  the computer ends the trade. The player's world (`state/world.rs`) keeps a trade it is visited in.
- **The wire** (protocol v161): `GameObservation::trade`, `TradeOpened`, `TradePassed`, `TradeClosed`,
  `Manage::Pass`, `NoTrade`, `NotActing`; a seat's commands outside its turn are numbered, bounded and
  journaled as any (`CommandBounds::per_turn`); a replay says `networked` (format 45, `<player> pass`).
- **A held artifact over a server** (`MCL-STUB-106` lifted): what a screen shows with an artifact on the
  cursor is `h3_game::held_artifact`, asked by `GameQuery::Held` in-process and over a server alike
  (`crate::held::Read`), so the hero screen's and every meeting's artifacts move in a network game, the
  backpacks' arrows too.
- **The screen** (`h3_map_view::meeting`: `Meeting::trade`, `Meeting::own`, `PASS`, `Open::synced`): the
  arrow of the player that acts, the button for him alone; his selection stays through the pass, its
  frame gone, as the original's. Who waits looks, turns either backpack in his window and leaves; the
  other's change gives both backpacks unturned, as the original's record written over his.
- **Play** (`crate::meeting_play::Hosted::follow`): the visitor's window as its decision's; the visited
  hero's player's opens on the other's turn once the walks he missed are shown, the visitor's last (since E24 M8,
  design-m8 §8.64), and the map stands idle (`Session::trade_due`), and closes what he had open (`KeptMessage::Trade`, as a battle's message does).
  Each pass reads the session and lays the screen out again where the trade changed; it closes with the
  trade: the visitor's OK, his turn's time, a seat handed over, the connection's loss.
- **OK by the visited hero's player** closes his own screen alone; with the action he passes it first
  (MCL-Q257 (b)). He does not get it back until the next meeting, as in the original.
- **An artifact on the cursor** as the action is passed or the screen closes, by either's OK, the turn's
  time or a lost connection, stays with its hero where it was picked up: nothing is sent (the user,
  2026-12-22). The original's goes to the visitor, or is lost or doubled.

**The artifact on the acting player's cursor** (`MCL-STUB-149` lifted, 2026-12-23; protocol v166): gone from
its place on the other's screen from the pick-up on, a backpack closed up behind it and its bonuses off the
hero's skills, as the record `swap_network_sync` sends after the press shows it. The game does not move it: the
acting seat says its place (`ClientMessage::TradeHeld`), the server checks it (this seat acts, in an open trade,
the place on its own hero holds something) and tells the other alone the hero without it
(`ServerMessage::TradeHeld`, `h3_game::trade_held`).

- **Nothing of the game's:** no number, no record, no journal, no hash; the spectators are told none. The
  other learns nothing but that it is held: he sees the hero whole.
- **It ends** with the seat's next command (a drop: its own messages first, so that nothing jumps back), the action
  passed, the trade's end and the acting seat's lost connection. A re-join is told afresh, and the screen says
  again at each pass what it still holds (`Remote::hold`).
- **Not told,** as in the original: a pick-up in a portrait's hero screen over the meeting (the records go at its
  close).

**The chat** (`MCL-STUB-153` lifted, 2026-12-23; read: `swap_manager_proc` 0x5B06C1 to 0x5B0748,
`chat_oldest_expired` 0x553DB0, `edit_key` 0x5BB05D), in every game:

- **The items:** the text 301 after the arrows, `smalfont.fnt`, colour 13, at the bottom; the edit 300
  last (before the button 302) over the status line, `TStatBar.pcx` its picture, 127 characters, no more
  than one line wide.
- **When the lines are drawn:** only as a line came or the oldest went (20 s after its first draw), up to 20
  lines, bottom up, and then the whole window: the selected stack's frame goes with it. So the map's
  older lines show from the next change on, not at the opening.
- **The edit:** the map's (Tab, Escape, Enter, F1 to F8's whispers); Escape empties the line and closes the
  edit alone, the status line left covered by the picture until the next hover. While it is open the hover
  writes nothing.
- **Ours:** `h3_ui::chat::ChatEdit` in the meeting's model, `h3_map_view::battle_chat::BattleChat` (the
  battle's from #1800) for the lines' lives and sounds, `window/talk.rs`' `Voices` for both hosts. The
  screen takes the map's lines as it opens and gives them back as it closes, a line that another player
  sends meanwhile among them.
- **Recorded** in a single game, six stills, each exact twice (`map/meeting/set.toml`, `chat-open` to
  `chat-expired`): the harness types into the edit. Over a server two windows on the loopback
  (`play/tests/trade.rs`, `a_line_typed_in_a_trade_shows_in_both_players_windows`).
- **Sounds:** the chat's own (`chat.wav`, `sysmsg.wav`, `timeover.wav`, `playexit.wav`), as on the map: their
  rows in `docs/exe/sounds.toml` name the exchange screen.

**Differences left**, each the original's slip, the server's way or a stub:

- One arrow is laid out where the original lays both out and hides one: the same picture.
- The other player sees each change as the engine takes it; the original's at the end of the press, and a
  portrait's hero screen's all at its close; an own hero's backpack turned shows at once in both. The
  server's way: every command is told as it is taken, and kept back it would show a state no longer true.
- A right press by the player who waits on his own worn combination shows its description alone: the
  original asks, and its yes changes his machine's copy only (a slip that parts the two games' states;
  MCL-Q103 (a), as on any turn of another player's).
- *(As the original's:)* the hero screen of the visited hero's player looks only, as on another player's turn
  (design-m8 §8.25).
- A lost connection is the server's: the seat is kept for its grace (SRV-Q39), and the trade ends as it
  goes to the computer, not at the loss.
- **The chat** in the exchange screen (the text 301, the edit 300; every game's): `MCL-STUB-153`.

## 6.62 The waits for a sound: on as the original's, or off as under HD (M6 T9, 2026-12-23)

**The user** (2026-12-22, 23:42, on MCL-Q89 and MCL-Q289): all his tests of the original ran with the HD
mod, which does not wait for sounds; the original itself does (`wait_for_sample` 0x59A4C0; what the Wine
recordings show too). *"Just build both variants now, and let waiting for sounds be the default."* So
§5.42's "no wait in play" fell, and one setting of the player's program turns every wait off.

**What the original waits for** (`exe.py` callers of 0x59A4C0 and `sample_wait` 0x599EC0; at most 4 000 ms from
the call, none without a sample playing: no driver, or Sound Volume 0):

| Where | The sound | Ours |
|---|---|---|
| a hot seat's cover after its OK, `covered_view_new_week` 0x4CA999 (a turn's start and a computer's attack on a human) | `NewWeek.wav` (5 759 ms) | **new in play** |
| the casts on the map (§6.58's seven places) | the spell's | T9's, behind the setting now |
| a building built, `town_screen_show_build` 0x5D6E6A; a hero hired in the town's Tavern, `town_tavern_click` 0x5D843C | `buildtwn.82M` (2.4 s, begun as the dissolve does) | **new**: until now the show ended with its pictures (the *provisional* of design-m7's sounds) |
| the battle's strikes, shots, deaths and spells | the stacks' and the spells' | the client lane's (`E17-design.md` §8.3), behind the setting now |
| the battle's start sound (`h3_view::sound::START_WAIT`, at most 10 s) | `Battle0x.wav` | the client lane's, **always waits**: `h3_battle_client::window::Setup` has no switch (its inbox) |
| a hero digs, `hero_dig` | — | the dig is not built |

**The setting:** `wait_for_sounds`, on by default. Off in the player's `settings.toml`:

```toml
[sound]
wait_for_sounds = false
```

or for one run `--wait-for-sounds off` (`h3-client shell --window`, `h3-map-view play`), which goes before the
file. No switch in the original's own dialogs: HD's menu (E29) is to show it. On, every wait is the
original's. Off, no wait begins and no sound is cut at a wait's end: it plays on, and no other time changes.
The recordings and the comparisons always wait (a replay reads no player's settings).

**How the cover's wait runs in play.** The window tells the loop how long the cover's sound is heard
(`Loop::cover_heard`: at the view's start and whenever it changes, by the sound volume or the device), none
where it is not heard; at the OK `Loop::cover_sample` takes the last told, else the recording's own length
(`HandOver::sample`), so the `seat-*` sequences and play run one path. The wait ends with the sound, 4 000 ms
after the OK or as the window's focus goes (`sound_focus_lost` 0x599C40), then the rest of the sound is cut (`Cue::CoverEnd`). A click made meanwhile is taken after it, in order. The headless check
replays the same facts (`Hosted::covers`, `Hosted::runs_on`).

- **A timed turn:** the time does not run during the wait, in the original (`turn_timer_start` 0x4C78F0 comes
  after `covered_view_new_week`, 0x4C781E) and here (`hand_start` starts the clock after it).
- **A network game** has no cover and no such wait at a turn's start (0x419CAE only fades the music), so no
  server's clock is held. A cast's, a build's and the battle's wait hold the one window's picture alone: the
  session is served as before.
- **The town:** the new building stands with its outline until `buildtwn` ends, then what followed at once
  before (`Screen::sample_heard`, given at the town's opening).
- **The focus:** one rule for the map and the town (`h3_map_view::waits`: the original's is one function, and
  the real library answers 8, not 4, for a sample the lost focus stopped): lost, the wait ends at once and what
  is left of the sound is cut; lost and regained before the wait, the sound plays on that much later. A hosted
  dialog is told the focus by its host (`Dialog::focus`), the town's cut sample comes back as `Dialog::cut`.
- **The battle, off:** play gives its ground no samples' lengths, so nothing in it waits, its sounds played all
  the same (`Battles::waits`).

**Tests, both ways:** `timeline/tests/seats.rs`
(`play_s_start_waits_for_the_cover_s_sound_as_it_is_heard_or_not_at_all`), `defends.rs`
(`the_attack_s_cover_box_wait_and_switch`), `sounding.rs`; `town/sequence/hall/tests.rs`
(`a_show_waits_for_its_sample_where_it_is_heard`); `h3-map-client`'s `dialogs/tests.rs`
(`the_waits_for_sounds_read_from_the_settings_file_s_table_on_by_default`) and both programs' options.
**Sounds:** none new; the rows of `NewWeek.wav` and `buildtwn.82M` say the wait.

## 6.63 A button the left button holds clicks at the right one's release too (M6 T9, 2026-12-23)

The user's answer for the battle (CLT-Q72 (a)), now for every window of the map. **One procedure for every DEF
button** (`def_button_create` 0x455EF0, whose handler is `def_button_message` 0x456190; the message box's own
buttons are made by it too, 0x4F6D10 in `message_box_build`): from the press on the button runs its own loop
(0x456338 to 0x45644B), which takes every message and leaves only at a kind 0x10 (the left button up,
0x45632D, 0x456448) or 0x40 (the right button up, 0x456338). Both go to 0x456451: a button still drawn down is
drawn up and answers its click. So nothing tells the two apart, and a right press under the hold opens nothing.

- **Before:** the windows with buttons of their own had it (the Altar, the Hill Fort, the University, the
  Tavern, the markets, the Thieves' Guild, the view of the world), and the map's boxes; not the boxes and
  dialogs over a window, nor the hero screen, the meeting, the army and recruit dialogs, the split dialog, the
  boat dialog, the town's level-up, boat, gate and split dialogs, the spell book's box, the puzzle's.
- **Ours:** at the right button's release a window whose button the mouse holds (`message::Open::holds_mouse`,
  of what shows on top) runs its left release. A scroll bar and a picture are no DEF buttons: as before.
- **Not here:** the town screen's own boxes and buttons (the town's sub-lane rewrites its left button,
  `map-client/e24-m7-t9-press`: its inbox).
- **Tests:** each model's (`tests/altar.rs`, `army.rs`, `army_open.rs`, `book.rs`, `creature.rs`, `hero.rs`,
  `hill_fort.rs`, `market.rs`, `meeting.rs`, `recruit.rs`, `university.rs`, `timeline/tests/shipyards.rs`,
  `h3_ui`'s `stats`), and play's over twelve windows,
  `a_button_the_left_button_holds_clicks_at_the_right_one_s_release_in_every_window`.
- **Sounds:** none new (the press's `button.wav` is at the press).

## 6.64 The spell book over the Altar's window (M6 T9, 2026-12-23)

`MCL-STUB-115`. `altar_worn_click` 0x5632A0, with nothing on the cursor and the left button on
the worn Spell Book (artifact 0, 0x563320): `spell_book_dialog` 0x59BDF0 of the Altar's hero with **the kind 2**
and the ground it stands on (`hero_tile_spell_field` 0x4E4FA0), run modal, its answer ignored. It is the hero
screen's call word for word, so the book is §6.21's: the bookmark last taken, every press its text, nothing cast;
the memory 0x684B40 is the one for all books. A right press on it shows the artifact's box, as before.

- **Ours:** `crate::book_play::Shown`, the hosted book without its session, now holds what the cast button's host
  (`book_play::Hosted`) held; the Altar's host opens it with `Opener::HeroScreen` over its window
  (`altar_play::Hosted::open_book`), gives it every input until it closes and then looks at the item under the
  mouse again, by a key not (`h3_map_view::altar::Open::back`, the window's own rule). Its page turns' clips, its
  cursor, its keys by the table (`Context::Book`), its samples and a server's late facts come with it.
- **Recorded** (`clients/map/altar/set.toml`'s `book` and `book-keys`, each three times, every pixel inside both
  boxes the same): the opening, Fly's hint, Dimension Door's text and its OK, Fly's text held, the combat bookmark
  and its second page, the close by the mouse and by Escape (the status line after each), opened again where it was
  left, Enter closing the book and not the window.
- **What the hero wears in the window** (the user, 2026-12-23): an artifact laid on the altar or held is off the hero
  in the original at once (`hero_remove_artifact` 0x4E2BD0), one put on is on it, so the book lists the spells of what it
  wears there; ours moves nothing in the engine before Done. `GameQuery::Book` takes the places the window holds
  elsewhere (`moved`, from `Stage::moved`): each off the hero, or on the worn position it is on there
  (`h3_game::book_with`, GAM-SPL-002). The asker's own hero alone, the places checked and bounded; a wrong one is
  no book, and nothing changes.
  **Recorded** (`set.toml`'s `book-tome`, twice, exact): with the Tome of Earth Magic on the cursor the book's click
  does nothing; the Tome on the altar, the combat bookmark's two pages without its spells; put on again, with them.
- **Tests:** `tests/altar.rs`; `h3-game`'s `tests/held.rs`; play's `the_altar_s_spell_book_opens_the_hero_s_over_the_window`
  and `the_altar_s_spell_book_lists_what_the_hero_wears_in_the_window`.
- **Sounds:** the book's own (its boxes' OK), none new.

## 6.65 An own Shipyard clicked from afar (M6 T9, 2026-12-23)

It was `MCL-STUB-135`. The stub said that the view tells neither the boat tile nor what stands there; it does
(`Object::boat_tile`, for a player of the owner's team, ADV-SHY-001; the boats and heroes in sight), so nothing of
the engine or the wire changed.

**The original.** The mouse's move sets the ship and the **click mode 8** over a Shipyard (class 87) of the player's
team: with a hero selected on the same level over its blocked tiles alone (0x40E7D0; its entrance is a walk's end),
with none over every tile of it (0x40E636). The click (`tile_click_path` 0x40A5D0 to `hero_move_loop` 0x407B80's
case 8, 0x4085A8): the mouse hidden, the adventure arrow set, then `visit_shipyard` 0x49E2E0 of the clicked tile
(§6.31), no walk, no movement points, no visit's sound:

1. `mobilize_hero` 0x4175E0 with 0, 0, 1: a hero lifted already stays; else the selected hero is chosen again (the
   view centred on it), without one the next that can move (`next_hero_find` 0x4BAA40), without any the town after
   the selected one (0x4BAB40).
2. The visit's boxes or its boat dialog: GENRLTXT 135 with the selected hero's name without a boat tile
   (**ADVEVENT 189 with no hero selected**: a player without a hero), 52, 330, or the dialog.
3. After it (0x4086BA to 0x408743): the minimap and the view drawn and shown, the terrain's track asked for (it
   plays: nothing), the mode and the mouse's tile forgotten, so the pointer stays the arrow until the mouse moves.
   **Neither the resource bar nor the status window is drawn** (MCL-Q287).

**Ours** (`timeline::shipyards`): `Loop::shipyard_click` runs the visit's own path (`Loop::tell_found`), its find a
recording's or asked of the host (`Loop::shipyard_asked`, `Hosted::shipyards`). Play (`crate::shipyard_play`) makes
it from the session's view (`h3_map_view::shipyard::own`: the object under the tile, its boat tile, a boat or a hero
there, the treasury against the ruleset's price); Build sends the engine's `AdventureCommand::BuildBoat`
(ADV-SHY-003, an ally's Shipyard's too), then the boat and the price show. A Build the engine refuses (a server's
game: the tile taken meanwhile) shows nothing, told in play's report.

- **Recorded** (`clients/map/sequences.toml`, each twice, the timeline and every frame exact): `shipyard-click`
  (Build), `-cancel`, `-taken`, `-poor`, `-blocked`, `-town` (a town selected first: the next hero chosen, its name
  in the box). Not recorded: a player without a hero (the harness's situations need one of Red's).
- **Played** (`map/games/shipyard-click.window.txt`).
- **Tests:** `timeline/tests/shipyards.rs`, `tests/shipyard.rs` (the engine's own Shipyard).
- **Sounds:** none new: the dialog's buttons' `button.wav`; no visit's sound (recorded silent, read: none asked).


## 6.66 The facts the client could not tell: moving on, the own faction, the Alliance's flag (M6 T9, 2026-12-23)

Three differences left by §6.57 and §6.58 needed the engine and the wire (`cross-lane` adventure and server
by the user's consent, 2026-12-22 23:12; protocol **v166**, no new message, no state, hash or replay moved).
A fourth had no answer that keeps the engine's rules (MCL-Q264); §6.68 has the user's.

- **Whether a hero can still move** (`MCL-STUB-145` lifted; ADV-MOV-018). `hero_can_move` 0x4E5F30 was read
  again whole: the tile's record under the hero (0x412BD0), its points +0x4D at least `cheapest_step_from`
  0x4B1880 of that tile with its Fly and Water Walk fields (−1 both in a boat); no neighbour is read. Its six
  callers: `next_hero_find`, a walk's and a key step's end, the path's click 0x40A89D and `hero_dig`
  0x40F1B2. The engine's `can_move` is the drop's own price (ADV-MOV-006, `ADV-QUIRK-17`), held to it by a
  test over every kind of tile. It is in the own hero's view beside its points and in `MovementChanged`,
  which is told too when it alone changed (Fly cast on Cursed Ground, a level of Pathfinding).
  Play takes it in `Loop::cast_points` (`Cast::can_move`), at a walk's end (`Move::can_move`) and in the
  lists (`engine::panels`); the reach is asked for none of them any more. **What changes for the player:** a
  hero in a closed pocket with points left still counts for End Turn's reminder and Next Hero. And one
  whose free boarding left it fewer points than a step's price no longer does, once the lists are told again.
- **The player's own faction** (`MCL-STUB-147` lifted; TWN-SET-001, MCL-Q291 (a)): `Player::faction`, a
  Random choice as the setup drew it, told to that player alone. Under Expert Disguise its hero's popup, the
  hero screen's list and the town screen's portraits show each stack as that faction's most valuable creature
  with no count, as its foes' do (`hero_displayed_army` 0x52EFDF).
- **The Angelic Alliance's flag** (`MCL-STUB-144` lifted; GAM-HER-005, GAM-TEM-003): `HeroFacts::alliance`,
  with the facts whose stacks' morale it is summed in: the hero's owner, and the open meeting's player for the
  ally's hero it met. The morale's description joins the alignments by it (`creature::of`), so reading it back
  from the numbers (`told_alliance`) is gone. A town's garrison without a hero takes the flag of the viewer's
  own heroes (0x4C6DF5).
- **A drop onto a combination with both backpacks full** (`MCL-STUB-142`; MCL-Q264). The original
  asks no backpack (0x5AF91C to 0x5AF956) and leaves the combination on the cursor. At the close
  `swap_manager_close` 0x5AED20 gives it to the visitor by `hero_give_artifact` 0x4E3070, whose refusal nobody
  tests before the cursor is cleared (0x5AED39, 0x5AED3E): where the visitor cannot wear it **it is lost**. The
  user wants the original's swap without that loss (2026-12-23): nothing sent until the combination has a place. Two of
  the engine's moves cannot always make it (a third artifact in the exchange, the turn's time between the two), so one
  command that is made whole or not at all does it (the user, 14:29): built, §6.68.
- **Who learns what** (`docs/06-security.md`): the first two are the owner's alone. `can_move` reads the hero's
  own tile, which it sees, and nothing around it, so it tells of no hidden tile or object. The flag says that
  one of the ally's heroes wears the artifact, never which; the stacks' morale told it already but for a bound.
- **Cost:** a command's `apply` with a sink that keeps events +3 % (callgrind, two golden replays), after a
  first version that built the whole pricing for each hero had cost +44 %. No bench observes or records.
- **Tested** in both games, on one machine and over the loopback server (`play/tests/facts.rs`, on the
  installation's archives): a door onto one tile of land in a pond, a door that leaves fewer points than a
  step's price, Disguise at Expert as Red and as Blue see it, and an ally's met hero whose other hero wears the
  Alliance.
- **Sounds:** none.

**The Admiral's Hat** (found here, built 2026-12-23): after a boarding or a landing play showed 0 points and a hero
that could not move on until the lists were told again. The original's `hero_boards_boat` 0x4A1010 and
`hero_lands_from_boat` 0x49E670 leave the new surface's share of what the step left. `Loop::moored` now sets 0 for a
recording alone and leaves the engine's points and its word (ADV-SEA-002, ADV-SEA-003, ADV-MOV-018), which came
with the walk; a key's step then has no tail of a hero that cannot move (0x40913E), Next Hero stays on, and the hero
sails or walks on the same day. Not recorded: no sequence has the Hat.


## 6.67 What the game told too little of: the minimap's marks, a map's rumour, the ally's lessons (M6 T9, 2026-12-23)

Three stubs of M6 that waited for the engine and the wire (`cross-lane` adventure and server by the user's consent of
2026-12-23), in protocol **v166** with §6.66's facts. No command, state, hash or replay changed.

- **The world view's minimap** (`MCL-STUB-120` lifted; ADV-INF-010, -011). `minimap_draw` 0x412C40 reads what is recorded
  on each tile, so a revealed mine, abandoned mine or town colours **every tile it is recorded on**, blocked or visitable,
  and a hero its own. The engine tells the tiles themselves (`WorldView::marks`, `wire::game::WorldMark`: a tile and an
  owner), not the objects' masks: a mask would tell of tiles the caster cannot see, and which object stands there. The
  symbols stay as they were. *Tested:* the minimap drawn from what is told is the whole map's, tile for tile, for View
  Earth and View Air (`h3-map-view`'s `tests/world.rs`).
- **A map's own rumour** (`MCL-STUB-134` lifted; GAM-RUM-005): `Rumour::Map { index, text }`, the text from the map the
  session holds (`h3_map::Texts::rumours`, bounded as the other map texts), to whoever may ask for the rumour. The
  client's own reading of the map file is gone, so one machine and a server's seat show the same.
- **The Scholar's box with an ally's hero** (`MCL-STUB-136` lifted; HER-SPL-007, GAM-TEM-003): the original names both
  lists (`meeting_scholar` 0x4A2940). `GameEvent::MeetingTaught` tells the visitor's owner each spell its hero taught,
  before the meeting opens; the ally is told its lessons as before, and nothing of the visitor's. The visitor's owner sees
  that hero's whole book from the opening on, so it learns nothing more by it.
- **Who learns what:** `docs/06-security.md`.
- **Sounds:** none.

## 6.68 A combination held with both backpacks full: one command, all of it or none (M6 T9, 2026-12-23)

`MCL-STUB-142` lifted by MCL-Q264 (a), `cross-lane` adventure and server; protocol **v167**, replay format **46**.
No state and no hash changed: the golden replays' format lines alone.

- **The original** (§6.66): a drop onto a worn artifact takes that one on the cursor (0x5AF91C to 0x5AF956), whatever
  room there is for it, and the next drop does so again. So an artifact A, dropped onto a combination C that does not fit
  back where A came from, lets C go onto a third, D, and D to where C was.
- **The rule** (HER-ART-009, `h3_heroes::held_changes`): an artifact taken up at a place, then a list of steps, each a
  drop (`check_drop`: what `hero_can_replace_artifact` 0x4E2840 asks, or the backpack's most; what lay there is in hand
  next), an assembly or a disassembly, on copies of the heroes. The Spell Book and the Catapult never move.
- **The command** (`Manage::Held { from, steps }`): the acting player's own hero and the one it meets, at most 64 steps
  (`MOST_HELD_STEPS`), refused whole, nothing changed, where a step is refused or something is left in hand
  (`ManageError::InHand`). An ally's hero takes a gift by it as by a move, and nothing is taken of it (GAM-TEM-003,
  MCL-Q214 (a)). It is never listed (GAM-MAN-002): each listed move is one of its steps, so the computer players, which
  choose from the listing or give `Manage::Artifact` of their own, never give it, and the simulator's action encodings,
  which index the listing, have no number for it.
- **The read** (`held_artifact` with the steps, `GameQuery::Held`): the heroes after them, the positions that take
  what is in hand, each backpack's refusal. `HeldLift::to` is none where both backpacks are full: the screen lights the
  position and holds on (`hero::Lift::InHand`).
- **The meeting** (`meeting::Open::steps`): with a backpack's place free a drop stays two moves (§6.57). Else the drop
  is a step, the next artifact is on the cursor, both heroes are shown from the read, and the command goes once nothing is in
  hand. The same drop again undoes the last step, as the original's puts the held one back. A drop's question is asked as
  ever, its yes an `Assemble` step. A refused command leaves each artifact where the game has it, none on the cursor.
- **Every close** (OK, a passed action, the turn's end, a lost connection) sends nothing: each artifact is where it was
  before the first was picked up (MCL-Q211 (b)). Under `Bugs::Original` the close gives what is in hand to the visitor by the same
  command, one more step; where it has no place the engine refuses it all, and the original's loss is not copied.
- **Never in a trade or with an ally's hero:** there the player's own hero's artifacts alone change places, and two that one
  hero wears always do (the same slots are needed after as before: a property test). So `TradeHeld` needs no steps.
- *Bound:* past 64 steps the read answers nothing and the screen undoes them all, told in play's report.
- **Tested:** the rule and the command over any steps (nothing lost or doubled, a refusal changes nothing, the same
  hash twice; the random games play a listed move by it one time in four); the presses without the installation
  (`h3-map-view`'s `tests/meeting.rs`); in play (`play/tests/hosted.rs`) the Knight's clover onto the Cleric's Statue
  of Legion, that onto his cards, the cards to her, both backpacks at 64: taken, refused, each close after one drop and
  two, the drops undone, the original's close with and without a place, and over the loopback server the turn's time
  and a lost connection with the Statue's successor held.
- **Recorded** in the original (`h3map.py meeting`, `clients/map/meeting/meeting-hand.toml`: `hand-one`, `-back`, `-two`,
  `-three`, `-closed`; both backpacks at 64), each twice, the whole screen exact, and what both heroes wear and carry after each: the
  reading of §6.66 holds. A close with no place for what is held was not recorded: the original loses it (read).
- **Sounds:** none.

## 6.69 A bonus's artifact told to its owner (M6 T9, 2026-12-23)

`MCL-STUB-148` lifted by MCL-Q265 (1), in protocol **v167** (`cross-lane` adventure and server). Who is asked, and when,
changed the same day: §6.70.

- **Told:** `GameObservation::bonus_artifact` (GAM-BON-004, `GameState::bonus_artifact`): the hero, the artifact and
  where the start put it, **to the bonus's owner alone**; every other player is told the kind (`Player::bonus`), as before,
  and a computer's believed world has no more. The state keeps it beside the bonus and does not hash it: the setup and the seed
  draw it, the hero's details hold it and no rule reads it.
- **Read** from the seat's first snapshot (`Seats::first_told`) while its game is in the seat's opening
  (`Seats::opening`); a seat taken again asks nothing. The single game and the hot seat read the same fact; the start is
  no longer built twice.
- *As first built* the network game's host alone was asked, over its loading screen, as the original's; the turn's
  time waited 15 s at most for his answer (MCL-Q168 (b)). Both gone with §6.70.

## 6.70 The start's combination asked in the game (M6, the user's decision at the hand test, 2026-12-23)

The user, of the hand kit `m6b`'s part 6: the question over the loading screen "seems to be a bug in the original; the
question should only appear inside the game, at the start of the player's turn" (MCL-Q265 amended, `MCL-QUIRK-100`).

- **When:** the first of the player's own first turn's boxes, before a timed event's, a town event's and the week's:
  - a view that begins in that turn (a single game, the first player of a network game): over the map as it opens
    (`Start::opening`);
  - a hot seat: after "<name>'s turn" and the wait for its sound (`Cover::events`, `Painter::play_seat`): the game's first player's over
    his map, a later one's over the map still covered, as the day's other boxes there (recorded: `seat-timed-event`); where
    the cover is followed by a replay of the others' walks (MCL-Q97 (b)), after it, with the turn's other boxes;
  - a view that waits for its turn (a network game's later player), or whose game a computer's turn in sight begins: before the
    turn's start's redraw (`Before::events`), put there as that turn is told (`Painter::start_asked`).
- **Whom:** every human whose own bonus completed a combination, each of his own; the original asks the machine's own
  player alone. *Not asked:* a hero that no longer wears every part as the turn comes (another player's turn before it
  may have taken one: `start_gain::still`).
- **A game loaded** asks nothing (`Game::loaded`; a server's: design-m8 §8.63). The original asks before the first turn, so no
  save of its holds the question open. Ours could: a game saved in its first turn after a No, before any command, asked
  again at its load until 2026-12-28. *Left:* a player whose first turn comes only after a load is never asked; the
  combination is put together on the hero screen (its right press).
- **The answer:** the loop tells it (`Loop::start_answers`, `Replay::start_answers`), the window plays it once: a yes the engine's
  `Assemble`, at once. What it makes of the hero's status is told back to the loop
  (`Loop::equipped`: the status window, the hero's choice and the window the start still to come shows), since the
  Angelic Alliance joins the alignments and so changes a mixed army's morale. The turn's time runs as in any turn; a box closed by
  its end is a no (the message box's own rule).
- **Gone:** the shell's play called before its fade (`Launch::asks`, `asks_at_start`), the ask's own window loop, `Session::begun`
  and `connect::Shown::host`. The server is untouched: its wait for a turn's screen (`TurnBegun`, MCL-Q168) is every turn's.
- **The comparison** stays (`h3map.py start --drawn`: `h3-map-view start` draws the four recordings' question over the loading
  screen); nothing of play is kept alive for it.
- **Tested:** the view's three places (`timeline/tests/turns.rs`), a single game and a hot seat with a combination each
  (`play/tests/start.rs`), a network game's two players each in his own first turn, the later one's grafted onto his waiting
  view (`remote/tests/setups/link/seat.rs`). *Played:* `clients/map/games/start-gain.window.txt` and
  `start-gain-seat.window.txt`; two real windows on `h3-server` (`connect --host`, `--join`, `--bonus artifact`): the guest,
  Red, asked over his map as it opened, the host, Blue, over hers as her turn came, each yes assembled. **Sounds:** none.

## 6.71 A specialist's Upgrade away from a town (M6, found at the closure, built 2026-12-24 to 28)

GAM-MAN-004 (E12 T46) in the windows that show an own hero's stacks: found on no list when M6's leftovers were looked
over, so built before it closed. Client alone; no protocol.

- **The original** (`creature_dialog` 0x4C6C50, read whole; survey `E09-hero-buildings.md` §8.5): whatever the town argument,
  the dialog tests the specialty of the hero it is passed (type 6: 0x4C6D5B to 0x4C6DEB); on the button's result 0x12C it
  pays and writes the slot (0x4C6EDF to 0x4C6F19), then returns: each caller goes on as after its OK or its dismissal. Who passes
  a hero and no town: the hero screen (0x4DDA3F, a garrison hero's from the town too; then `hero_screen_refresh`), the meeting
  (0x5AF459, the hero of the stack's side, 0x5AF427; then `swap_selection_reset`), the army dialog and a garrison's exchange
  (0x5D4D21, the row's hero +0x74, none for the upper row; then the click's end 0x5D4D80), and the Kingdom Overview
  (0x51F02A, `MCL-STUB-7`'s).
- **One path** with the town's bars: `creature::Upgrade` (the target, the price, whether the treasury holds it, the
  engine's command), its question laid out once (`crate::hero::upgrade_box`), its Yes the dialog's `Answer::Command` as the
  dismissal's. Where the offer comes from differs alone: a town's bars the engine's answer (`GameQuery::TownScreen`), away
  from a town `creature::specialty`, from the view by the engine's own `h3_heroes::upgrade_specialty` and
  `h3_towns::upgrade_price`. `creature::open_away` opens the three windows' dialogs.
- **None** for an ally's hero (A-87: the original's hot seat offers a team-mate's; the engine takes no change of an ally's,
  GAM-TEM-003), a group's or a garrison's stack, the held dialog, on another player's turn (the hero screen's slots take no
  press then), and for a trade's visited hero's player, as his Dismiss (GAM-TEM-005). Any hero of the type has it, whichever map
  or scenario gave him.
- **The price on the map's resource bar at once** (`hero_play::price_of`, `Dialog::enlisted`; on the town screen's too under its
  hero's screen): the original draws the bar again only as the window closes (recorded: `upgrade-yes` of the army dialog,
  3 600 gold paid, no pixel of the bar changed), a slip as the boat's from afar, decided so by MCL-Q287 (b); the original's
  profile keeps it. The window's own slot and the hero's figures are the engine's view after the command.
- **Situations** may name a campaign's hero (`type = 147` Dracon, `148` Gelu, beside `class`), who is none of his class's
  eight.
- **Recorded**, each exact twice, the army and the treasury after compared too: the hero screen's 15 (`upgrade…`: the button, the
  question with twelve times 300, No, Yes, a second kind of creature, a stack past the treasury and its click, no gold at
  all, creatures not his, the held dialog; Dracon's Monks and Arch Mages), the meeting's 8 (each of two specialists' own stacks
  alone), the army dialog's and the exchange's 9 (the group's and the garrison's rows none).
- **Tested:** the offer (`tests/creature.rs`), the three models, and play in every window, over a server and at the turn's
  end (`play/tests/specialist.rs`). *Played:* `clients/map/games/specialist.window.txt` (Gelu's screen, then Dracon met).
- **Sounds:** none new: the Upgrade and the question press through `h3-ui`'s standard button (`button.wav`).
