# E24: known differences from the original on M7's and M8's review lists (and M1 to M5's)

Read-only audit, 2026-12-22, on `/home/claude/wt/rule` (380260aca0, `shared/faithful-rule`). Nothing built, nothing run.
Rule: `docs/08-work-process.md`, "Faithful to the original". Lists: `docs/epics/E24-map-client.md`, "## Review lists"; older ones `E24-archive.md`.

**How to read it**

- M7's list has no numbers; the key at the end gives each bullet one, in the list's order (7-1 to 7-34). M8's are its own (8-1 to 8-44).
- One item can hold several points, so it can stand in several groups. (a) counts points; the other groups count items.
- (c) also takes a difference held by an **open question**: it is registered, but see "Asked, and ours is not the original's meanwhile".
- "Code" = looked at in the code today; "docs" = the design or the list alone.
- **Accepted with the list** = the user accepted a whole list (M7: 2026-12-16) and no record shows this difference put to him by itself.
  By itself he was asked R1 (no spell book in an ally's town) and R2 (the Transformer works at Cancel): `E24-log-m7.md`, "M7 T8's checkpoint".

**Counts**

| | (a) points | (b) items | (c) items | (d) items | (e) items |
|---|---|---|---|---|---|
| M7 (34 items) | 11, in 5 items | 4 | 6 | 9 | 16 |
| M8 (44 items) | 12: 10 in 9 items, 2 beside the list | 13 | 22 | 4 | 9 |
| M1 to M5 (grep only) | 4 | not counted | not counted | 3 seen | not counted |

---

## M7, the town screen

### (a) Known, and neither built, stubbed, asked nor answered

| Item | The original | Ours | Design | Size | Slip of the original? | State |
|---|---|---|---|---|---|---|
| 7-1 press volume | `button.wav` at volume 64, about half | at full effects volume, in **every** map and town dialog (`Cue::Effect` carries no volume; the battle client has 0x40) | §7.63; `sounds.toml` 0x4568B8 says so | small | no | not accepted; code |
| 7-1 held buttons | a button goes down under the mouse and up as it leaves; sample again on coming back | on the town screen (Exit, Split, the hall's, fort's, guild's, Blacksmith's, Transformer's buttons) the press is not drawn at all by mouse, only the sample; no sample on coming back. By key it is drawn | §7.20, §7.63; `Screen::down` "draws no button the mouse holds" | medium | no | the look accepted with the list (7-11), the sample not; code |
| 7-1 build's show | waits for `buildtwn` to end (at most 4 s; about 2.4 s against 1.2 s of show) before the restore; so does the Tavern's hire | ends at 1.2 s, the sound still playing; the Tavern's hire and the ship's show alike | §7.25 step 5, §7.63, §7.69 | small | no | not accepted; code |
| 7-1 Transformer's sound | the converted stack's death sound is cut when the window closes | plays on | §7.63 | small | no | not accepted; docs |
| 7-1 terrain music | at a walk's end the terrain's track is asked for after the last tile's visit | before it | §7.63 (0x408153) | small | no | not accepted; docs |
| 7-11 hero portraits | the bars show the hero's own portrait, a map's repainted one too | the type's portrait on the town screen's bars; the other windows show the own one (MCL-Q61 (a), built by M6) | §7.20; `town/played.rs`, `hero` | small | no | accepted with the list; code |
| 7-11 OK boxes | only the OK button (or its keys) closes a box | a left press **anywhere** closes an OK box over the town screen | §7.20, §7.35; `town_play.rs`, `input_of` | small | no | accepted with the list; code |
| 7-21 visit boxes | the Mana Vortex's box goes to the town's owner, the other visit boxes to the hero's owner, whenever that player sits at this machine | only the viewer's own hero's boxes; they differ with an ally's hero alone | §7.21, §7.63 "R8 (a)" | needs engine (the events go to the hero's owner alone) | no | "open, minor" in `sub2/QUEUE.md`; no stub, no question; code |
| 7-30 split mode after a switch | after a switch in split mode, a select draws the frame of its place alone (0x5D4C79) | draws the split frames in every place | §7.62; list item | small | the mode surviving the switch looks like one | accepted with the list; docs |
| 7-32 ally's hero, screen | the portrait of an ally's hero, visiting or in the garrison, opens his hero screen | opens nothing (told in the report) | §7.30 "Left"; list item R3-3 | needs wire (his details) | no | accepted with the list; docs |
| 7-32 ally's hero, book | the guild offers the spell book to an ally's hero who visits your town, for your gold | no offer | §7.35, §7.62; `played.rs`, `book_offer` | needs engine and wire | perhaps (you pay for an ally) | accepted with the list; R1 was about an ally's **town**; code |

### (d) Never compared, or not read

| Item | What is open |
|---|---|
| 7-3 | a new game without a hero: ours selects town 0, the original's byte "stays 0", not recorded |
| 7-4 | the visit's boxes of a hero hired in the town's Tavern (read §7.69, modelled from the build's, no recording) |
| 7-19 | the town's luck under the Hourglass of the Evil Hour; a held window's close with a stack selected; the redraw between two level-ups; a disabled Dismiss staying drawn on another's turn |
| 7-24 | the hover at a build show's end after a visit's boxes, or with the mouse moved during the show |
| 7-25 | the Blacksmith's keys; a right press on the Transformer's buttons; the creature type's dialog opened modal |
| 7-29 | the hall's held popup in motion; Enter and Escape in the building's dialog |
| 7-30 | keys while a list arrow is held; whether a hover runs at a switch's end |
| 7-31 | the panel's picture after a change that follows a build (ours follows the reading) |
| 7-33 | the frame in the hero screen's list for a garrison hero: the original finds no row, ours takes the first |

### (b), (c), (e)

- **(b) 4:** 7-4 (MCL-Q313 (c)), 7-15 (R1, the log's checkpoint), 7-17 (R2, the same), 7-18 (MCL-Q309 (b), narrowed so that no id leaks: security).
- **(c) 6:** 7-6 (MCL-Q302), 7-11 (`MCL-STUB-7`: the market's screens and the Castle Gate; MCL-Q38: the list's order), 7-18 (MCL-Q310, `TWN-STUB-18`),
  7-19 (`MCL-STUB-126`), 7-28 (`MCL-STUB-5`), 7-29 (`MCL-STUB-206`). Beside the list: MCL-Q301; `MCL-STUB-207` (the replay's).
- **(e) 16:** 7-2, 7-5, 7-7, 7-8, 7-9, 7-10, 7-12, 7-13, 7-14, 7-16, 7-20, 7-22, 7-23, 7-26, 7-27, 7-34. The list's text is out of date for several:
  7-12, 7-14, 7-16, 7-26 and 7-27 were settled by T8b, 7-34 and 7-19's Upgrade by R6 (§7.85); 7-11's "no right button in play" by R4-4.

---

## M8, the network game

### (a) Known, and neither built, stubbed, asked nor answered

| Item | The original | Ours | Design | Size | Slip of the original? | State |
|---|---|---|---|---|---|---|
| 8-6 ally's hero | an ally's hero who leaves his town's garrison stands on the map at once | missing until something shows him anew | §8.51 fm1, "A gap of the engine's facts" | needs engine (he is told by name alone) | no | only in the adventure lane's inbox; docs |
| 8-8 shield | at a computer's turn the shield covers the minimap until its next draw | no shield | §8.24 | small | looks incidental | docs; code agrees |
| 8-9 a town just taken | a town you take is in the list and can be chosen | its slot does nothing until your next day; hot seat too, since M5 T6c | §8.51 fm2, "Seen, not fixed"; `timeline.rs`, `captured` | small | no | code |
| 8-10 ally's meeting | an ally's hero meeting yours opens the exchange screen on your machine too (message 1064) | nothing opens | §8.25, §8.28 | large: engine and wire | no | the item itself says "no stub". M6's branch `map-client/e24-m6-t9-network` announces a "network meeting" (§6.61, not written there yet): check the overlap |
| 8-10 ally's town | a click on an ally's town selects it, on your turn too | does nothing | §8.24; `timeline.rs`, `unselected_at` | medium (the list holds own towns only) | no | code |
| 8-17 chat in a battle | the battle screen draws the chat and has an edit (read in part) | no typing; the others' lines show when the map returns | §8.30, §8.37 | lines in the log small, the edit medium; the client lane's crate | no | marked [LOOK], but no question or stub; docs |
| 8-27 town's name in the end's box | a goal's or loss's box names the town | the name is empty for a town you never saw | §8.50, T8b "Left" | small, needs wire | no | docs |
| 8-29 attacked while waiting | the attacked hero (else town) is selected, the view centred on it, the game's window brought to the front | the view goes there only if no walk was in sight; no code raises the window | §8.49, §8.50 step 5 | small | no | code |
| 8-38 seated anew | a player moved to another colour keeps the town and hero chosen | both set to Random | §8.51 fs2 ("Ours") | small, server | **yes**: a town the new colour may not have would reach Begin | docs |
| 8-40 names | 20 characters | the server takes 19, the client cuts the last | §8.46 "Known" | small, server | no | the item says "better changed"; docs |
| beside the list | Search with a refused join shows a second box with the error's text | one box, the reason on standard error | §8.40, §8.46 "Left" | small | no | docs |
| beside the list | the Host and Search edits wrap a long text | a character past the box is refused | §8.46 | small | no | docs; the file's own remark |

### (d) Never compared, or not read

| Item | What is open |
|---|---|
| 8-8 | the cursor shown while another's hero walks (0x482010 not read); the panel and music kept when you select on another's turn; the order of commands without a step in sight |
| 8-9 | whether a town opened on another's turn shows a visit's boxes; an army slot's press on the hero screen; what a waiting town screen does when a town is lost |
| 8-31 | the cursor under Quick Combat's boxes |
| 8-33 | **every network screen** (list with rows, scenario screen as host and guest, chat, waits, corner windows): from readings alone; the kit `m8-net` settles them |

### (b), (c), (e)

- **(b) 13:** 8-9 (MCL-Q103 (a)), 8-11 (Q97 (b)), 8-14 (the user's choice, §8.37), 8-15 (his choice, §8.38), 8-18 (Q106 (b)), 8-23 (Q150 (a)),
  8-25 (Q148 (b)), 8-26 (Q149 (a)), 8-27 (Q151 (a)), 8-30 (Q98, Q110, Q111), 8-35 (Q116 (a)), 8-41 (no transfer window, §8.52), 8-43 (the fair computer: AI-Q10, ADR-0027 point 4).
- **(c) 22:** by stub 8-4 (`MCL-STUB-50`, `CLT-STUB-6`), 8-5 (`-14`), 8-18 (`-36`), 8-24 (`-58`), 8-27 (`-4`), 8-31 (`-40`, `-41`), 8-41 (`-54`), 8-44 (`-55`);
  by open question 8-6 (Q58), 8-9 (Q105), 8-12 (Q167, Q168), 8-15 (Q109), 8-18 (Q131, Q140), 8-20 (Q108), 8-22 (Q171), 8-23 (Q146, Q147, Q177), 8-27 (Q174), 8-28 (Q152),
  8-32 (Q95, Q96), 8-34 (Q130), 8-35 (Q122 to Q128), 8-39 (Q100);
  **only once M6's closure merges:** 8-7 (`MCL-STUB-137`, not in this checkout), 8-13 (built there, design-m6 §6.50).
- **(e) 9:** 8-1, 8-2, 8-3, 8-16, 8-19, 8-21, 8-36, 8-37, 8-42. 8-37 is out of date: since §8.52 a choice shows at once. 8-21 (each command waits for a round trip) has no
  counterpart in the original but is the most felt of these.

---

## M1 to M5, still true

By grep over `E24-archive.md` for the brief's words and "not built", "not read"; not a full reading.

| From | The original | Ours | Where | Size | Slip? | State |
|---|---|---|---|---|---|---|
| M3 T7b1, T6b2 | a right press on the adventure screen holds a popup: heroes', towns' and monsters' quick views, an object's text, the list rows' views, the minimap's and buttons' help | **nothing, on any turn** (`Action::RightPress` is empty) | `E24-design.md` §4.14, §4.15; design-m8 §8.24 | large, in steps; much is on the wire (v54, v144, v146) | no | accepted with M3's list. The user met it in kit `m7b` ("probably a known gap"); the inbox says no task holds it. M6's `e24-m6-t9-casts` branch names Visions' popups next. Code |
| M4 T2c | a right press on a level-up's offer holds the skill's description | nothing | `levels.rs`, "Not built"; §5.5 | small | no | accepted with M4's list; code |
| M5 T8 | a map's timed event with neither text nor resources shows an empty box (read; the same box recorded for a town's event) | no box | design-m7 §7.45, §7.46; `paint.rs`, `event_told` | small | **yes**, an empty box | written *provisional* as "not read"; read since, in the inbox (2026-12-10); code |
| M2 T6a2 | a music track's file is opened at once | silence until the track is decoded (about 180 ms at a hand-over) | `audio.rs`; the M2 list | small to medium | no | accepted with M2's list; docs |

Not compared (d), seen on the way: the hero chosen after one is lost (ours the first in the list; M4 T5b2); the turn's clock under the System Options (M5, E27 M5 T1b);
how the original shows a computer's results in sight (M4 T6, waits for E31).

Beside the lists: three adventure rows of `docs/exe/sounds.toml` are `missing` (0x4AAB70, 0x4C6FB6, 0x599650), the lane's own; the process calls such a row a bug.

---

## Asked, and ours is not the original's meanwhile

The rule: until the user answers, the original's stands. By their entries in `docs/OPEN-QUESTIONS.md` (not each checked again in the code):

- **M7:** Q302 (a name with `%`), Q310 (no tactic for a computer), Q38 (the town list's order).
- **M8:** Q58, Q95, **Q96** (every battle opens with the same sound and track), Q100, Q105 (hidden information), **Q108** (Enter does nothing), Q126, Q128, Q131, Q140, Q146,
  Q147 (state-corrupting: fixed at once is allowed), Q152. Q167, Q168, Q171 and Q172 have no case in the original.
- **M4 and M5:** Q40, Q43, Q44, Q45, Q46, Q48, Q49, Q63, Q85, Q92, Q93; most wait for a fact from the engine lanes.

---

## Key: M7's bullets in the list's order

1 press sample and the town's samples (T8b); 2 play's wake (T8b); 3 a turn's first selection (T8b); 4 Tavern and University on another's turn (T6e2); 5 the screen's table (T1a1);
6 the panel (T2b); 7 the screen over time (T2c1); 8 boxes (T2c2a); 9 popups (T2c2b); 10 selection, Space, switches (T2c3); 11 the screen in play (T3a1); 12 heroes' moves (T3b2b);
13 the hall (T4c1); 14 the hall over the screen, the build's show (T4c2); 15 fort and guild in play (T5d1); 16 hires (T5d2); 17 town-only windows in play (T6a4); 18 Thieves' Guild (T6b3, T6b4);
19 M6's dialogs over the screen (T6d3, T6d4); 20 the facts asked (T90 read-in); 21 a visit at the opening (T3a2); 22 the bars' windows' close (T3b1); 23 a visit at an event's build (T6c3b);
24 a build's visit (T7c1); 25 town-only windows drawn (T6a3); 26 events' boxes (T6c3a); 27 the same in a single game (T6c3b); 28 the same in play (T6c4); 29 the hall's popup and keys (R2-2);
30 closure fixes (T8); 31 the picture after a build (R3-5); 32 an ally's hero in your town (R3-3); 33 the garrison hero's screen (R3-1); 34 a specialist's Upgrade (T92d).
