# Map client sub-lane 1 — QUEUE archive (E24 M6)

Finished tasks and informational inbox items of `map-client-sub1`'s `QUEUE.md`, moved here
verbatim (`docs/08-work-process.md`, "Keeping the start-of-session reading small"). Read on
demand: grep a task's id.

## Tasks (moved at M6 T4a, 2026-12-09)

### E24 M6 T8 — M6's closure

- **Scope left:** the rest of M6's review list (the epic, "Review lists") read with the user, what
  changes cut with him; by his rule of the same day (`docs/08-work-process.md`, "Faithful to the
  original") each **known** difference the list still calls *provisional* built as the original's, or a
  stub with the task that closes it, before M6 closes; M6 archived (`E24-archive.md`), the README's E24 row (a `shared/` pull request).
- **Acceptance:** the exit; the user's checkpoint.
- **Depends on:** nothing. **Status:** the reviewers' 65 findings fixed, asked or stubbed and every
  branch merged 2026-12-22 (`map-client/e24-m6-closure`; design §6.50 to §6.56, the log's "M6 T8");
  the kit `m6a`'s hand test passed the same day (the log's "M6 T8's hand test").
  Its review list went on as T9 (the log's "M6 T9" entries).

### E24 M6 T1 — the army's parts (cut by the user at its start, 2026-12-04: T1a to T1c)

The army's parts the hero screen, the meeting and the town screen share: the creature dialog, the
split dialog, the army dialog's two bars. Cut in three; the message box under the creature dialog
made one in `h3-ui` (the user's choice over extending the map's copy). **T1a done** 2026-12-04
(the log's "M6 T1a": one message box and the creature dialog in `h3-ui`, `h3_ui::message` and
`h3_ui::stats`).

#### E24 M6 T1b — the creature dialog on the map and the split dialog (cut by the user at its start, 2026-12-04: T1b1, T1b2)

The user's choices at T1b's start: two pieces, the creature dialog **with its facts** first (each
stack's numbers with the hero's, its morale and luck with their sources, added to the engine's view
under T0's `cross-lane` consent), then the split dialog; both **recorded over the original's hero
screen with the host masked** (the order kept: play reaches them with T1c's army dialog, then T3's
hero screen); and (17:54) **`cross-lane` into the ai and battle lanes to avoid duplicated
derivations** (the computer's port of a stack's morale and luck shared, not copied). The reading:
design §6.1.

##### E24 M6 T1b1 — the creature dialog on the map with its facts

**Done** 2026-12-04 in two parts (the log's "M6 T1b1, part one" and "part two": the engine's facts
at protocol v108, PR #1416; eight recordings over the original's hero screen exact,
`h3map.py creature`, MCL-Q200). The Upgrade's seam told in `../QUEUE-ARCHIVE.md`'s inbox.

##### E24 M6 T1b2 — the split dialog

**Done** 2026-12-05 (the log's "M6 T1b2": `h3_ui::split`, `h3_map_view::split`, `h3-map-view split`,
`h3map.py split`; fifteen recordings over the original's hero screen exact).

#### E24 M6 T1c — the army dialog and a mine's Leave Guards (cut by the user at its start, 2026-12-05: T1c1, T1c2)

The army dialog (`army_dialog_with` 0x5D12B0 over `garrison_dialog_create` 0x5CE830's two bars;
GAM-DEC-004: a join's group or a reward's creatures with no room) and a mine's Leave Guards
(ADV-MIN-002). The user's choices at T1c's start: its overlap with M7 T2b checked first (the
garrison bars alone: `map-client-sub2` builds `h3_map_view::garrison`, T1c works around it and
builds on it), then two pieces. The reading: design §6.3.

##### E24 M6 T1c1 — the army dialog drawn and recorded as it opens

**Done** 2026-12-05 (the log's "M6 T1c1": `h3_map_view::army`, `h3-map-view army`, `h3map.py
army`; twenty-five recordings exact; MCL-Q201; TCOMMAND's keys, `cross-lane` by one word in the
client lane's test with the user's consent).

##### E24 M6 T1c2 — the army dialog's moves and the dialog in play

**Done** 2026-12-05, whole (the user's choice; the log's "M6 T1c2": the clicks' modes 1 to 5
and the right press as the engine's commands, the dialog hosted in play in place of its notice,
`crate::army_play`; twenty-two recordings more exact, Leave Guards walked off and on again;
MCL-Q202, MCL-STUB-101).

### E24 M6 T2 — the recruit dialog (cut by the user at its start, 2026-12-05: T2a, T2b)

The recruit dialog for a dwelling's and a Refugee Camp's hire (GAM-DEC-008, `Decision::Hire`,
`HireAnswer`; the dwelling's hire question play asks since M5 T6e1 leads to it), its counts, cost
and maximum, built so that the town screen's recruitment (M7) opens the same dialog with a town's
dwelling; read, recorded and compared. The user's choices at T2's start: two pieces, the seam as
T1c's (drawn and recorded with its controls first, then the purchase and play), and **the War
Machine Factory taken in T2** (its machines through the same dialog and decision). The reading:
design §6.4.

#### E24 M6 T2a — the dialog read, drawn and recorded

**Done** 2026-12-05 (the log's "M6 T2a": `h3_ui::recruit`, `h3_map_view::recruit`,
`h3-map-view recruit`, `h3map.py recruit`; eighteen recordings exact).

#### E24 M6 T2b — the purchase, the dialog in play and the War Machine Factory

**Done** 2026-12-05, whole (the user's choice; the log's "M6 T2b": the purchase and
`creature_type_dialog_create` read, `h3_map_view::recruit::Open`, the hire questions asked and the
dialog hosted in play, `crate::recruit_play`; twenty-one recordings more exact: the War Machine
Factory, a Refugee Camp, an ally's; MCL-Q203; sub2's inbox told).

### E24 M6 T3 — the hero screen (cut by the user at its start, 2026-12-06: T3a, T3b, T3c)

The hero screen (`hero_screen_proc` 0x4DD2D0, `hero_screen_refresh` 0x4E1A50,
`hero_screen_redraw_stats` 0x4E16D0) from the hero list's portrait and a hero clicked on the map.
The user's choices at T3's start: three pieces, the facts **whole** in T3a (over a cut of the
looks from the totals), and the looks as **a public table in the observation** (over a field of
`HeroInfo` with a fold's gap and over an index on the events). The design: §6.5.

#### E24 M6 T3a — the facts in the engine's view

**Done** 2026-12-06 (the log's "M6 T3a": MCL-Q61, Q65, Q66 built at protocol v114, game state
hash v47, map import v33; the adventure replays re-recorded; play reads them, the client's tables
gone).

#### E24 M6 T3b — the screen drawn and recorded as it opens (cut by the user at its start, 2026-12-06: T3b1, T3b2; T3b3 added by the user's answer to MCL-Q204)

The user's choice at T3b's start: the still first (every item as the screen opens), then the
mouse. The reading (`hero_screen_create` 0x4DE710, `hero_screen_refresh` 0x4E1A50 whole): design
§6.6.

##### E24 M6 T3b1 — the screen's still

**Done** 2026-12-06 (the log's "M6 T3b1": nine recordings exact, the situations giving the
Catapult and the experience; MCL-Q204, the engine's heroes lack the Catapult).

##### E24 M6 T3b2 — the screen's mouse (cut by the user at its start, 2026-12-06: T3b2a, T3b2b)

The user's choice at T3b2's start: the status line first, then the boxes.

###### E24 M6 T3b2a — the status line

**Done** 2026-12-06 (the log's "M6 T3b2a": `hero_screen_hover` 0x4DB660 read whole, design §6.7;
`hero::hint` and `hero::Open`, keys `map.hero.hint.*` over HEROSCRN, `cross-lane` by one word in
the client lane's test with the user's consent; thirty-one recordings exact).

###### E24 M6 T3b2b — the boxes (cut by the user at its start, 2026-12-07: T3b2b1, T3b2b2)

The user's choice at T3b2b's start: the hero's own boxes first, then the things' boxes.

###### E24 M6 T3b2b1 — the hero's own boxes

**Done** 2026-12-07 (the log's "M6 T3b2b1": design §6.8; the primary skills', the specialty's, the
experience's, the spell points', morale's and luck's and the secondary skills' boxes, left and
right; `h3map.py hero`'s presses; twenty recordings exact).

###### E24 M6 T3b2b2 — the things' boxes

**Done** 2026-12-07, whole (the user's choice; the log's "M6 T3b2b2": design §6.9; the portrait's
biography, an artifact's description and SoD's combination questions, the Catapult's box, the
buttons' right-press texts, the army's creature dialog held, a listed hero's quick view
(`hero_displayed_army` read whole); thirty recordings exact; MCL-STUB-102; sub2's inbox told).

##### E24 M6 T3b3 — every hero's Catapult in the engine (MCL-Q204 (a); the user, 2026-12-06)

**Done** 2026-12-07, whole (the user's choice; the log's "M6 T3b3": the core's Catapult a war
machine's artifact, "the same way the other war machines are done", every hero record wearing it,
game state hash v48, `cross-lane`; the replays and reports re-recorded; ninety hero recordings
exact without the situations' Catapult, `worn = []`).

#### E24 M6 T3c — the screen's actions and the screen in play (cut by the user at its start, 2026-12-08: T3c1, T3c2)

The user's choice at T3c's start: two pieces, the screen in play with its buttons and the army's
moves first, then the artifacts' moves; `judgement-day.window.txt`'s fix (the inbox) with T3c1.
No engine change: the engine's `Manage` (`Army`, `Formation`, `Tactics`, `Artifact`, `Assemble`,
`Disassemble`, `Dismiss` with protocol v98's `Critical`) is there.

##### E24 M6 T3c1 — the screen in play, its buttons and the army's moves (cut by the user mid-task, 2026-12-08: T3c1a, T3c1b)

The user's cut mid-task (the play's half being code, not recordings): the moves and buttons first,
the screen in play after.

###### E24 M6 T3c1a — the moves and buttons read, drawn and recorded

**Done** 2026-12-08 (the log's "M6 T3c1a": design §6.10; `h3_map_view::hero::Open`'s moves,
buttons and windows; twenty-one recordings exact, the engine's army and flags the original's;
MCL-STUB-103).

###### E24 M6 T3c1b — the screen in play

**Done** 2026-12-08, whole (the user's choice; the log's "M6 T3c1b": design §6.11; the hero screen
hosted from the list's slot and the map, its moves the session's, its dismissal the engine's with
the hero dissolved off the map at the close, the army dialog's portrait; `judgement-day.window.txt`
in step; sub2's and the client lane's inboxes told).

##### E24 M6 T3c2 — the artifacts' moves (cut by the user at its start, 2026-12-08: T3c2a, T3c2b)

The user's choices at T3c2's start: the held artifact first (read, drawn and recorded, the
engine's moves played in `h3-map-view hero`), then the combinations and play; the hero's stats
while one is held **a read of the engine, no state** (over the engine's stats kept and over a
held place in the hero model). The reading: design §6.12.

###### E24 M6 T3c2a — the held artifact read, drawn and recorded

**Done** 2026-12-08 (the log's "M6 T3c2a": `GameState::artifact_off`, `cross-lane`;
`h3_map_view::hero::Held`, `crate::held`; twenty-two recordings exact, `worn-to-backpack-gap` the
original's gap, MCL-Q205; MCL-Q206; MCL-STUB-104, -105).

###### E24 M6 T3c2b — the combinations' questions and the artifacts' moves in play (cut by the user at its start, 2026-12-08: T3c2b1, T3c2b2)

The user's choices at T3c2b's start: two pieces, the combinations' questions first (in
`h3-map-view hero`), then the artifacts' moves in play; the original's once-per-player memory of
a combination's question (the player record's bits +0xE8) **the client's, per session** (over the
engine's player state, `cross-lane`, and over a question at every completing drop): lost when a
game is reloaded.

###### E24 M6 T3c2b1 — the combinations' questions

**Done** 2026-12-08 (the log's "M6 T3c2b1": design §6.13; the right press's yes the engine's
`Assemble`/`Disassemble`, a drop's question once per player and combination, the move at its
answer; `hero::Open::with_combinations`; twelve recordings exact; `judgement-day.window.txt` run
again).

###### E24 M6 T3c2b2 — the artifacts' moves in play

**Done** 2026-12-08, whole (the user's choice; the log's "M6 T3c2b2": design §6.14; the held
artifact's reads the `Host` seam's G read, `MCL-STUB-106`; the moves in play with the give-back
at the close and the memory per player in the hot seat's seat, `MCL-STUB-105` lifted; the artifact
cursor (type 4) drawn, twelve held recordings exact with it; `hero-artifacts.window.txt` run).
**T3 done.**

### E24 M6 T4 — the meeting and a garrison's exchange (as it stood before its cut)

- **Scope:** the meeting of two heroes (GAM-DEC-003; `meeting_exchange_screen` 0x4AADF0: both
  armies and artifacts, HER-ART-005) and a map garrison's exchange (GAM-DEC-009, `ArmyRef`'s map
  garrison while its exchange is open), on T1's and T3's parts; read, recorded and compared.
- **Acceptance:** both in play in place of their notices; their recordings exact.
- **Depends on:** T3 (done). **Status:** next.

## Inbox items (moved at M6 T4a, 2026-12-09)

- 2026-12-08 (the lane, E24 M8 T3b, `map-client/e24-m8-t3b`; **for your screens, nothing to
  change; merge `master` before your next push**): protocol v126 tells the map's texts
  (`OfferKind::OpenBox { text }`, `Fight { text, guards }`, the events' `text`; design-m8 §8.12):
  `window::Session::bodies` and `paint::Bodies` are gone, `Session::sod` tells the hero screen's
  edition (`sod_map`), `Ask::OpenBox` carries its own text; `paint::for_live` and `live_walks`
  take no map bodies (`MCL-STUB-28` lifted).
- 2026-12-08 (the lane, E24 M8 T3a, `map-client/e24-m8-t3a`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its open decision
  whole (`ServerMessage::GameDecision`, protocol v123, design-m8 §8.11; `SRV-STUB-5` lifted), so
  `Host::decision` is gone: `HotSeat::decision` and `Session::decision` read the seat's own view,
  and `Session::view` shows a hire, a market, a University, an Altar or a Hill Fort open with its
  view (`recruit_play::hire_view` is the view). `Host::facts` and `Host::army` stay until T3c
  and T3d.

## Moved at M6 T4b2b (2026-12-09)

### Tasks

##### E24 M6 T4b2 — its boxes and every move (cut by the user at its start, 2026-12-09: T4b2a, T4b2b)

On T4b1's screen, read, recorded and compared (`h3-map-view meeting` playing the engine's
commands in-process, as `hero`). The user's cut: the boxes and the portraits' hero screens, then
every move and OK's close.

###### E24 M6 T4b2a — the boxes and the portraits' hero screens

**Done** 2026-12-09 (the log's "M6 T4b2a"; design §6.17: twenty-seven recordings exact).

###### E24 M6 T4b2b — every move and OK's close

- **Scope:** the armies' moves (`swap_army_click` 0x5AF2B0's selection, `swap_army_move`
  0x5B0DA0's refusals, the split dialog with both flags 1, the creature dialog's Dismiss while that
  army keeps another stack, Split and Shift) with their status texts and frames
  (`sub_5AEDC0`); the artifacts' (`swap_worn_click` 0x5AF590, `swap_backpack_click` 0x5AF990: the
  book and the Catapult never traded, GENRLTXT 22; a drop's swap or insertion; the held artifact
  and its cursor, T3c2's; the lit positions, `swap_worn_refresh`'s frame 144 over the layers; a
  combination's question's yes) and the backpacks' arrows; the buttons (`sub_5B10D0`); OK's close
  with the held artifact given back to the visitor (`swap_manager_close`).
- **Acceptance:** each move as recorded; the heroes' armies and artifacts after the inputs the
  original's.
- **Depends on:** T4b2a (done). **Status:** next.

### Inbox (done by T4b2b's merge of `master`)

- 2026-12-09 (the lane, E24 M8 T4b, `map-client/e24-m8-t4b`; **nothing to change; merge `master`
  before your next push**): `host::Host` has three more methods (`seat_number`, `whole`, `wait`;
  `Local`'s: the number itself, `true`, `false`), `Remote::wait` is the trait's now, and
  `crate::script` and `play::in_turn` are generic over the seats' host; the hot seat's behaviour is
  unchanged (its tests as before). Protocol v132: `CreateMapGame` and `UploadMap` carry
  `computers` (design-m8 §8.17).

- 2026-12-09 (the lane, E24 M8 T3e1, `map-client/e24-m8-t3e1`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its own heroes'
  details when they changed (`ServerMessage::GameDetails`, protocol v130, design-m8 §8.15;
  `SRV-STUB-7`, `-8` lifted), so the seat's view (`Session::view`, the hero screen's) holds an
  artifact picked up, bought or won where it landed, a new day's spell points and a level-up's
  offered levels; `Told::Ended` is gone (a seat's view after its battle is its frames' alone,
  the hot seat's tests compare it with the engine's but for the fold's open stubs).

- 2026-12-09 (the lane, E24 M8 T3d, `map-client/e24-m8-t3d`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its own heroes'
  armies when they changed (`ServerMessage::GameArmies`, protocol v129, design-m8 §8.14;
  `SRV-STUB-9` lifted), so `Host::army` is gone: `HotSeat::army` and `Session::army` read the seat's
  own view (a hire's purchases, the creatures joined, a battle's survivors). A record's visit's
  battle carries the army its record told (`engine::Battled::army`, `visits::Told::Fight`'s and
  `Guarded`'s `army`).

## Tasks (moved at M6 T4b4, 2026-12-10)

### E24 M6 T4 — the meeting and a garrison's exchange (cut by the user at its start, 2026-12-09: T4a, T4b)

The meeting of two heroes (GAM-DEC-003) and a map garrison's exchange (GAM-DEC-009, `ArmyRef`'s
map garrison while its exchange is open), on T1's and T3's parts; read, recorded and compared,
both in play in place of their notices. The user's choice at T4's start: the garrison's exchange
first (the army dialog's base), the meeting's screen after.

#### E24 M6 T4a — a map garrison's exchange

**Done** 2026-12-09 (the log's "M6 T4a"; design §6.15: fifteen recordings exact, the exchange
hosted in play as the army dialog, `MCL-STUB-7` narrowed).

#### E24 M6 T4b — the meeting (cut by the user at its start, 2026-12-09: T4b1 to T4b4)

The meeting's exchange screen (`meeting_exchange_screen` 0x4AADF0, `swap_manager_create`
0x5AE500, `swap_manager_proc` 0x5AFDF0, `swap_manager_close` 0x5AED20; survey `E08-army.md` §2.3,
§3.2, §5.2): read, recorded and compared, in play in place of its notice. The user's cut: the
screen as it opens with its status line, then its boxes and moves, then an ally's hero's facts
(the user's `cross-lane` consent given at the cut), then the meeting in play.

##### E24 M6 T4b1 — the screen as it opens, and its status line

**Done** 2026-12-09 (the log's "M6 T4b1"; design §6.16: twenty-six recordings exact,
`h3_map_view::meeting`, `h3-map-view meeting`, `h3map.py meeting`).

##### E24 M6 T4b2 — its boxes and every move (cut by the user at its start, 2026-12-09: T4b2a, T4b2b)

**Done** 2026-12-09 (the log's "M6 T4b2a", its follow-up and "M6 T4b2b"; design §6.17, §6.18):
T4b2a twenty-seven recordings exact (two more by its follow-up), T4b2b taken whole by the user
(the hero screen's parts shared), fifty-five exact; MCL-Q207 to Q211.

##### E24 M6 T4b3 — an ally's hero (cut by the user at its start, 2026-12-09: T4b3a, T4b3b)

The meeting with an ally's hero (GAM-TEM-003, as `details` and `army` since E10 T3b1): the
engine's view and the wire first, then the screen drawn, recorded and compared.

###### E24 M6 T4b3a — its facts in the engine's view and on the wire

**Done** 2026-12-09 (the log's "M6 T4b3a"; `cross-lane`, the user's consent given at T4b's cut):
`h3_game::hero_facts_of`, `observe`'s `HeroInfo::facts` for the visitor's owner while the meeting
is open, protocol v133 (`GameFacts` after the own heroes', the close's end in the fold); both
lanes' inboxes told.

###### E24 M6 T4b3b — the meeting with an ally's hero drawn, recorded and compared

**Done** 2026-12-10 (the log's "M6 T4b3b"; design §6.19; taken whole by the user): `hero::met`,
the owner tests' gifts alone, twenty-six recordings exact; `cross-lane` (MCL-Q212: the engine
takes a merge onto an ally's hero's stack of its creature); MCL-Q213 to Q215.

##### E24 M6 T4b4 — the meeting in play

**Done** 2026-12-10 (the log's "M6 T4b4"; design §6.20; taken whole by the user): the meeting
hosted in play in place of its notice (`crate::meeting_play`), the held reads of the hero dropped
on (`Host::artifact_held`'s two heroes), `meeting::Open::with_artifact_moves`;
`meeting.window.txt` 47 of 47 frames exact; `MCL-STUB-7` narrowed. **T4b done; T4 done.**

## Inbox (done by T5f1, 2026-12-15)

- 2026-12-15 (the adventure lane, E12 T28b, `adventure/e12-t28b`, `cross-lane` server; taken
  from the lane's inbox at T5f1, its cast part M6's; **T5f1 acts on it**): Visions and Disguise
  are cast on the map since this change (`GameEvent::SpellCast` as every cast; ADV-INF-004): the
  original shows **GENRLTXT 66** to a human at either cast (`adventure_spell` 0x41C490, Visions'
  case 0x41C551, Disguise's likewise; E12's increment 3 design note §42). Protocol v142: the own
  hero view's `DaySpells` holds the two levels (`visions`, `disguise`, the mastery 0 to 3, none
  when off), told after the command as `DaySpellsChanged`. View Earth and View Air stay refused
  until E12 T34 (`ADV-STUB-19`).

Done by T5f1 (design-m6 §6.29): Visions shows 66; **Disguise shows no box** (`adventure_spell` 0x41C607 read, `cast-disguise` recorded: the note above is corrected in the adventure lane's inbox); View Earth and View Air a notice under `MCL-STUB-109`.

## Tasks (moved at M6 T5f2, 2026-12-16)

### E24 M6 T5 — the spell book and the casts on the map (cut at its start 2026-12-10)

- **Scope:** the spell book moved from `h3_view::book` into `h3-ui` (`cross-lane` with the client
  lane, consented at T0; the battle's use and captures unchanged) with its adventure spells and
  the map's boxes; the casts (`GameCommand::Cast`, GAM-SPL-001; the inbox's E08 T142a, T143a and
  T143b notes: Fly, Water Walk, Summon and Scuttle Boat, Dimension Door, their cursors under
  `faithful`, `CastFailed`'s boxes, `DaySpellsChanged`; E09 T78's Town Portal) as the engine
  casts them; read, recorded and compared. **The information spells** (Visions, Disguise, View
  Earth, View Air: the user at the cut) are left to E12's increment 3, which binds them
  (`ADV-STUB-19`): the book lists them, their click in play a notice under a stub (T5f); the
  world view built when E12 binds them.
- **The cut** (the user, 2026-12-10, the six offered; each may be cut again at its start):
  - **T5a** the book moved into `h3-ui` (`h3_ui::book`, `BookLayout::checked`; the battle's
    draws its own free functions): **done** 2026-12-10 (the log's "M6 T5a").
  - **T5b** the book's facts in the engine's view: **done** 2026-12-10 (the user's choice: a
    query asked as the book opens, `GameQuery::Book`, protocol v135;
    `h3_game::GameState::book_spells`, GAM-SPL-002; the log's "M6 T5b").
  - **T5c** the book on the map, cut in two by the user at its start (2026-12-10; three
    offered; design §6.21):
    - **T5c1** (**done** 2026-12-10, the log's "M6 T5c1") the book drawn as it opens from the
      cast button (kind 1) and the hero screen's Spell Book (kind 2), with the remembered
      bookmark, tab and page by kind; its turns, hover lines and keys (the map's table); its
      boxes (GENRLTXT 207's; a spell's whole text with its picture in an OK box) and the right
      button's held boxes (a place's text and picture; the others' `Help.txt`), recorded and
      compared; a damage spell's damage the engine's (the user's choice: `BookSpell::damage`,
      protocol v138, `cross-lane` into `h3-battle`, `h3-game`, `h3-protocol`; GAM-SPL-002).
    - **T5c2** (**done** 2026-12-10, taken whole by the user, the log's "M6 T5c2") the book in
      play through the `Host` seam's `GameQuery::Book`: the cast button and C, the hero screen's
      Spell Book (`MCL-STUB-104` lifted); a cast closed and reported (`MCL-STUB-107`), one memory
      per session (the battles' link `MCL-STUB-108`). **T5c done.**
  - **T5d** (**done** 2026-12-15) the casts without a target recorded, cut in two by the user
    at its start (2026-12-11; three offered; design §6.23):
    - **T5d1** (**done** 2026-12-11: the log's "M6 T5d1", design §6.23) every case that shows
      only the book's close and a box: Fly and Water Walk (their
      casts, the boat's GENRLTXT 193 and Water Walk's charged cast afloat, the silent nothing of
      a level on or Angel Wings and Boots of Levitation worn), Summon Boat's chance and refusals
      on M4 T2d3's timeline (GENRLTXT 334, 335, 336 free, 337 charged), the ground's refusals
      (Cursed Ground's 748 above level 1, an anti-magic garrison's 685); recorded and compared,
      the outcome in the `[[cast]]` table, the engine's refusals and failures mapped to the same
      boxes for T5f. With it the engine's fix (MCL-Q216, the user's: `cross-lane` into
      `h3-game`): Summon Boat's 336 free, after its draw.
    - **T5d2** (**done**) Town Portal below Advanced, cut in two by the user at its start (2026-12-11; two
      offered; design §6.24):
      - **T5d2a** (**done** 2026-12-11: the log's "M6 T5d2a", design §6.24) its four refusals,
        each a free OK box after the book's close (GENRLTXT 126 the movement points, 125 no town
        of the team, 136 in a boat, 124 the nearest town occupied); recorded and compared, the
        engine's refusals mapped to the same boxes for T5f.
      - **T5d2b done** the cast that lands, cut in two by the user at its start (2026-12-14; three
        offered: the landing then the fix, the fix then the landing, whole):
        - **T5d2b1 done** 2026-12-14 (the landing read, design §6.25; built; `cast-portal-lands`
          exact; MCL-Q219 confirmed by a run not kept; the log's "M6 T5d2b1").
        - **T5d2b2 done** 2026-12-15 (taken whole by the user; the engine's fixes MCL-Q218 (a)
          and MCL-Q219 (a), `cross-lane`, the adventure, town and ai lanes' inboxes told;
          `cast-portal-in-town` exact; `cast-portal-guild` not kept, design §6.26; the log's
          "M6 T5d2b2").
  - **T5e done** 2026-12-15 (taken whole by the user; the log's "M6 T5e (part A)" and "(part
    B)"): the casts with a target recorded — Dimension Door's and Scuttle Boat's target dialogs
    and cursors, 732, 71, 339, 126, 338 (eight recordings exact, design §6.27); Town Portal's
    town list from Advanced, `h3_ui::town_gate` shared with the Castle Gate, the caster's own
    town listed (four recordings exact, design §6.28).
  - **T5f** the book and the casts in play through the session (`legal_cast_targets` for the
    targets; `casts::portal_list` for Town Portal's list), the information spells' notice under
    a stub, a window game; the adventure cursor set back at a cast box's close, the original's
    book cursor behind `--bugs original` (MCL-Q217 (b), the user, 2026-12-11); the book's close
    with no cast (Escape: the harness's `[[cast]]` with `spell = -1`, `live` to parse it; the
    close redraws (288, 233) to (743, 292), design §6.26). **With it the engine's change of
    MCL-Q220 (a)** (the user, 2026-12-15; `cross-lane` into the adventure lane's
    `h3-adventure`, its inbox told then): Dimension Door's target on the caster's own tile
    accepted under `faithful` (lands in place, charged as a landing), refused under
    `strict-fixed` (`NotFree` today in every profile).
    **Cut in two by the user at its start** (2026-12-15; four offered: two by target, three,
    the engine's change first, whole):
    - **T5f1 done** 2026-12-15 (design-m6 §6.29, the log's "M6 T5f1"): the casts without a
      target through the session (`Session::cast`, `casts::played`, `Loop::add_cast`), Visions'
      GENRLTXT 66 (Disguise shows none: the reading and `cast-disguise` agree, the adventure
      lane told), View Earth and View Air a notice (`MCL-STUB-109`), MCL-Q217 (b), the book's
      Escape close; `cast-visions`, `cast-disguise`, `cast-escape` exact twice;
      `book-casts.window.txt` 178 of 178 frames exact; `MCL-STUB-107` narrowed.
    - **T5f2 done** 2026-12-16 (design-m6 §6.30, the log's "M6 T5f2"; taken whole by the user at
      its start, four offered: three, two by spell, the engine first, whole): the casts with a
      target in play. The targets by a query (the user's choice of three: a new `GameQuery`, a
      `Host` read with the wire stubbed, the book's answer carrying them): `GameQuery::CastTargets
      { hero, spell }`, protocol v145, its answer with the refusal the original shows before its
      dialog (`refused`, *provisional*), `cross-lane` server; MCL-Q220 (a)'s engine change
      (`ADV-QUIRK-86`, `quirk.adventure.door_onto_own_tile`, registered by the shared pull
      request #1713, `cross-lane`); the door's and the scuttle's dialogs and Town Portal's list
      in play; `cast-door-own` exact twice; `book-targets.window.txt` 222 of 222 frames exact;
      `MCL-STUB-107` lifted.
- **Acceptance:** the book and every adventure spell the engine casts played through it; their
  recordings exact.
- **Depends on:** T3 (done). **Status:** done 2026-12-16 (T5a to T5f).

## Inbox (done by T6c2b, 2026-12-17)

Taken by T6c2b: the 2026-12-16 entry's (1) read and answered (MCL-Q226: the original's kept, the
move not aborted; its (2) informational); the 2026-12-10 entry built (the guild from the map
Tavern hosted over the dialog, design-m6 §6.36). Verbatim:

- 2026-12-16 (`map-client-sub2`, E24 M7 T8b, `map-client/e24-m7-t8b`; **one for you, the rest
  informational**): (1) **For you** (the user's hand test of kit `m7a`): in the hero screen, a right
  click while an artifact is held "should probably abort" the move: read the original's
  `hero_screen_proc` for a right press with an artifact on the cursor. (2) Built in your models by
  T8b (no change needed from you): every button of the hero screen, the meeting, the army, recruit,
  split and creature dialogs, the level-up and the spell book's box plays `button.wav` at its press
  (`h3_ui::press`; `Dialog::sounds()` has no default now); the level-up over the town screen plays
  `nwherolv` as the map's. The sound ledger `docs/exe/sounds.toml` (shared #1719) names your rows
  (`hero`, `spellbook`): a task of yours sets their status (`docs/08-work-process.md`, "Sounds").

- 2026-12-10 (`map-client-sub2`, E24 M7 T6b4, `map-client/e24-m7-t6b4`; **for the tavern dialog,
  when you host it; nothing to change now**): the Thieves' Guild's window is hosted in play
  (design-m7 §7.44): `crate::thieves_play::Hosted::open(s, fixed, &guild)` over the map (the
  `Dialog` of `dialogs::host`; its hover, Exit and right presses its own), opened today from a
  Den of Thieves' box. The tavern dialog's button 11 (`thieves_guild_new` with −1: the viewer's
  tavern count, its towns with a Tavern or Castle's Brotherhood; a map Tavern counts nothing)
  opens the same window with the guild the engine answers `GameQuery::ThievesGuild` with: add a
  `Session` method asked without waiting as `Session::offer` is (`play.rs`'s `hot.ask`,
  `GameAnswer::ThievesGuild { guild }`), the dialog's video paused while it runs
  (`videos_pause`, `videos_resume`). Recorded as stills at levels 1 to 4 from a town's Tavern
  (`h3map.py thieves`, `tavern-1` to `-4`; design-m7 §7.42); level 0, a map Tavern's, waits for
  yours.

## Tasks (moved at M6 T6e, 2026-12-22)

From T6's entry (E24 M6 T6, the other visit windows).

- **T6c cut at its start with the user (2026-12-17, MCL-Q222):** **T6c1** the tavern dialog read,
  drawn in `h3-ui` (the town's too) and recorded exact, with the week's rumour **modelled in the
  engine first** (the user's choice of three: the dialog draws the rumour it is given with play
  showing none under a stub, the engine's model now, the rumour left out and masked): **T6c1a**
  the engine's rumours (`new_day_week_events`' roll at 0x4C8D48: `rumour_pick_text` 0x4CCF20,
  0x4CCFB0 and 0x4CD170 read, the new game's draw; the rumour and the text rows' used flags in
  the state, told in the player's own view; `TWN-STUB-25` lifted; `cross-lane` adventure and
  server), **T6c1b** the dialog (0x5D7EC0 with `TAVERN.BIK`, the two offers, the selection, the
  hints, Recruit's disabled cases, the right-click hero popup) on that rumour; **the skewed text
  pick fixed in both rulesets** (the user's choice of three: faithful keeps it, fixed in both,
  kept in both): the marked flag's row, no quirk flag; the crash at 256 unused fixed. **T6c2**
  play (the hire through the engine, the Thieves' Guild button at level 0, a window game, sub2
  told). **T6c1a and T6c1b taken together** for the session of 2026-12-17 (one branch,
  `map-client/e24-m6-t6c1`, the engine first). **T6c1 done** 2026-12-17 (design §6.33, §6.34;
  the log's "M6 T6c1a", "M6 T6c1b"; MCL-Q223 answered: the leaders' shifted statistic and the
  Grail's column-only direction fixed in both, the Grail's terrain told).
- **T6c2 (next):** the map Tavern in play in place of its notice: the dialog hosted on
  `Decision::Tavern` (`Recruit(slot)` → `TavernAnswer::Hire`, Cancel → `Close`), the rumour asked
  by `GameQuery::Rumour` as it opens (protocol v149), the clip decoded (`h3_view::clip::Video`,
  frames named by `clip_picture`) and paused around the held hero screen and the guild window,
  the Thieves' Guild button (`Thieves` → `GameQuery::ThievesGuild` at level 0, sub2's window
  hosted over the map), the press samples from `Open::sounds`; **play shows the fixed profile for
  MCL-Q224 and MCL-Q225** (the user, 2026-12-17: each hint shown at once; the second offer's
  portrait drawn after a missing first; the recordings keep `Bugs::Original`); a window game;
  `MCL-STUB-7` narrowed; sub2 told of the hosting. The design: §6.34 ("What T6c2 needs").
  **Cut at its start with the user (2026-12-17, the Thieves' Guild button the seam):**
  **T6c2a** (branch `map-client/e24-m6-t6c2a`, **done** 2026-12-17: design §6.35, the log's
  "M6 T6c2a", `tavern.window.txt` exact) the dialog in play
  on `Decision::Tavern`: the rumour by `GameQuery::Rumour`, the clip running and paused around
  the held view-only hero screen, Recruit → `TavernAnswer::Hire`, Cancel → `Close`, the press
  samples, the fixed profile for MCL-Q224 and MCL-Q225, a window game, `MCL-STUB-7` narrowed,
  sub2 told; **the guild's button a tracked stub** (`MCL-STUB-110`: pressed, nothing opens).
  **T6c2b** (branch `map-client/e24-m6-t6c2b`, **done** 2026-12-17: design §6.36, the log's
  "M6 T6c2b", the level-0 still exact twice, `tavern.window.txt` exact; with the inbox's
  2026-12-16 reading, MCL-Q226 (a): the original's right press with an artifact held kept) the
  guild's button at level 0: a `Session` query for `GameQuery::ThievesGuild`
  asked as `Session::offer` is, sub2's `thieves_play::Hosted` over the dialog with the clip
  paused (`videos_pause`, `videos_resume`), the level-0 still recorded from a map Tavern
  (`h3map.py thieves`, the inbox's 2026-12-10 entry), the window game extended, `MCL-STUB-110`
  lifted.
- **T6d (the market) cut at its start with the user (2026-12-17), by map object** (four offered:
  by map object, by layer (all five screens read, drawn and recorded, then play), screen by
  screen, whole): the window (`market_window_run` 0x5EA130, one dialog a screen, its globals
  E08's `E08-trades.md` §3) built in `h3-ui` so that the town's Marketplace hosts it (M7), each
  piece read, drawn, recorded exact and put in play on `Decision::Market` in place of its notice:
  **T6d1** the Trading Post (kind 1, five Marketplaces, no hero): the window's frame and screens 0
  (resources for resources, `market_resources_create` 0x5DF5F0, `_redraw` 0x5EA6E0, `_proc`
  0x5ECFE0; `MarketAnswer::Trade`) and 1 (the transfer, `market_transfer_create` 0x5E16C0,
  `_redraw` 0x5EAF50, `_proc` 0x5ED550; `MarketAnswer::Transfer` to the window's recipients), the
  buttons between them, Leave; **T6d2** the Freelancer's Guild (kind 3, screen 4, creatures sold,
  `market_sell_creatures_create` 0x5E7C80; `MarketAnswer::Sell`); **T6d3** the Black Market (kind
  2, screen 2, an artifact bought, `market_buy_artifact_create` 0x5E3730; `MarketAnswer::Buy`) in
  play, and screen 3 (an artifact sold, the town's alone through the Artifact Merchants: the
  inbox's E09 T58b note, `MarketAnswer::SellArtifact`) recorded from a town for M7 to host.
  **T6d1 taken alone** for the session of 2026-12-17 (branch `map-client/e24-m6-t6d1`); done
  2026-12-18. **T6d2 taken whole** by the user for the session of 2026-12-20 (three offered:
  whole, read-drawn-recorded first with play after, whole with T6d3's reading; branch
  `map-client/e24-m6-t6d2`); done 2026-12-21. **T6d3 cut by the user at its start (2026-12-21),
  by screen** (three offered: the Black Market now, whole, the Black Market with screen 3's
  reading): **T6d3a** the Black Market (screen 2 read, drawn, recorded exact and in play: the last
  map market off `Notice::Market`), taken for the session of 2026-12-21 (branch
  `map-client/e24-m6-t6d3a`); **T6d3b** screen 3 (a town's artifact sale, never read yet: the
  hero's artifacts and their prices) read, drawn and recorded from a town for M7 to host.
  **T6d3b taken whole by the user (2026-12-21 evening)** (three offered: whole, drawn first with
  the town's recordings next, whole with kind 0's screens 0 and 2 recorded on the way; branch
  `map-client/e24-m6-t6d3b`): screen 3 read to the end (E09 T52's survey §2.4 has most of it:
  `market_sell_artifact_create` 0x5E5730's items, `_redraw` 0x5EBE80, `_slot` 0x5EA5D0, `_proc`
  0x5EDF60, `market_artifact_sale_rate` 0x5ECDC0; its hint and right press new), drawn in
  `h3_ui::market` (`Screen::SellArtifact`, the hero's 18 worn positions and five backpack places
  with the arrows), laid out by `h3_map_view::market` from `MarketWindow::artifact_sales` and the
  hero's artifacts, recorded exact twice from a town (a Marketplace with the Artifact Merchants,
  the harness's market opened from the town screen). **MCL-Q228 answered (a):** SoD's fifth misc
  position is not shown (the original's 18 frames; `TWN-QUIRK-20`'s sale reached after a move in
  the hero screen, as the original). T-20 (`TWN-QUIRK-18`, the price of the place shown) as
  MCL-Q217 (b): the engine's prices in play, the original's labels after a scroll under
  `Bugs::Original` for the comparisons.

## The HANDOFF's record of T1 to T6d (moved at M6 T6e, 2026-12-22)

**T1 done** (the army's parts: T1a #1406,
  T1b1 #1416/#1427, T1b2 #1438, T1c1 #1446, T1c2 #1456); **T2 done** (the recruit dialog: T2a
  #1463, T2b #1470); **T3 done** (the hero screen, 2026-12-06 to -08: T3a #1483 (protocol v114),
  T3b1 to T3b3 #1489 to #1519, T3c1a #1525, T3c1b #1530, T3c2a #1541, T3c2b1 #1550, T3c2b2 #1552:
  the moves in play, the held reads the `Host` seam's G read `MCL-STUB-106`); **T4 done**
  2026-12-09 to -10 (the meeting and a garrison's exchange, each piece cut with the user: T4a the
  exchange hosted as the army dialog; T4b1 #1569, T4b2a, T4b2b, T4b3a #1592 (protocol v133),
  T4b3b #1601 (`cross-lane`, MCL-Q212 to Q215), T4b4 #1605 the meeting in play (taken whole by the
  user: `crate::meeting_play`, the held reads of the hero dropped on, design §6.20); the log's
  entries, design §6.15 to §6.20). **T5** (the spell book and the casts on the map) **cut at its
  start with the user** 2026-12-10 into six (the queue's T5: T5a the move, T5b the book's facts,
  T5c the book drawn, T5d and T5e the casts recorded, T5f play; the information spells left to
  E12): **T5a done** #1610 (`h3_ui::book`, `cross-lane` into the client lane's `h3-view`, the
  battle unchanged); **T5b done** (the user's choice: a query asked as the book opens,
  `GameQuery::Book`, **protocol v135**, `h3_game::GameState::book_spells`, GAM-SPL-002;
  `cross-lane` into the adventure and server lanes', their inboxes told). **T5c** cut in two by
  the user (2026-12-10, design §6.21): **T5c1 done** (#1624: the book drawn from the cast button
  and the hero screen with its boxes, 32 recordings exact; the damage the engine's, the user's
  choice: `BookSpell::damage`, **protocol v138**, `cross-lane` into `h3-battle`, `h3-game`,
  `h3-protocol`, their inboxes told); **T5c2 done** (taken whole by the user: the book in play
  from the cast button and C and the hero screen's Spell Book through `Session::book`,
  `MCL-STUB-104` lifted; a cast closed and reported, `MCL-STUB-107`; one memory per play session,
  the battles' link `MCL-STUB-108`; design §6.22, `book.window.txt` 61 of 61 frames exact): **T5c
  done**. **T5d** cut in two by the user (2026-12-11, design §6.23): **T5d1 done**
  (every case that shows only the book's close and a box: Fly, Water Walk, Summon Boat's chance
  and refusals, the ground's; twelve recordings exact; `h3_map_view::casts` maps the engine's
  refusals and failures to the same boxes for T5f; the engine fixed, `cross-lane`, MCL-Q216:
  Summon Boat's 336 free after its draw). **T5d2** cut in two by the user (2026-12-11,
  design §6.24): **T5d2a done** (Town Portal's four refusals below Advanced, GENRLTXT 126, 125,
  136, 124, each a free OK box; four recordings exact; `casts::refused` maps the engine's
  `NoPoints`, `NoTown`, `InBoat`, `Occupied` for spell 9). **T5d2b** cut in two by the user
  (2026-12-14, design §6.25): **T5d2b1 done** (the landing: `hero_relocate` 0x41D930's drawing
  read, built, `cast-portal-lands` exact; the harness's `[[cast]]` `to` and `revealed`;
  MCL-Q219 found by the reading and confirmed by a run not kept: the traveller lands lifted and
  learns no guild spells at the landing, answered (a)); **T5d2b2 done** (taken whole by the
  user: the engine's fixes, `cross-lane`: the caster no obstacle to its own town, `h3-adventure`
  `state/portal.rs`, TWN-TPT-002; the traveller learns no guild spells at the arrival, `h3-game`
  `guild::learn_garrison`, TWN-TPT-003, TWN-GLD-005; `cast-portal-in-town` exact;
  `cast-portal-guild` not kept, the book's Escape close to T5f; design §6.26): **T5d done.**
  **T5e done** 2026-12-15 (taken whole by the user, built in two parts: Dimension Door's and
  Scuttle Boat's target dialogs, their cursors and boxes 732, 71, 339, 126, 338, eight
  recordings exact, design §6.27; Town Portal's town list from Advanced, `h3_ui::town_gate`
  shared with the Castle Gate (sub2's inbox told), the caster's own town listed, four
  recordings exact, design §6.28; the engine untouched). **T5f** (play) cut in two by the user
  (2026-12-15, by target): **T5f1 done** (the casts without a target through the session:
  `Session::cast`, `casts::played` turns the engine's answer into the loop's `live::Cast`,
  `Loop::add_cast`; Visions' 66, Disguise no box (the adventure lane told), View Earth and View
  Air a notice `MCL-STUB-109`; MCL-Q217 (b) built (`Bugs::Fixed` sets the adventure cursor, the
  comparisons keep the original's); the book's Escape close; `cast-visions`, `cast-disguise`,
  `cast-escape` exact; `book-casts.window.txt` 178 of 178 frames exact; `MCL-STUB-107` narrowed;
  design §6.29). **T5f2 done** 2026-12-16 (taken whole by the user: the casts with a target in
  play; the targets by `GameQuery::CastTargets`, the user's choice, protocol v145, its answer
  with the refusal the original shows before the dialog, `cross-lane` server; MCL-Q220 (a)'s
  engine change, `ADV-QUIRK-86` registered by the shared #1713, `cross-lane` adventure; the
  door's and the scuttle's dialogs and Town Portal's list from Advanced in play;
  `cast-door-own` exact; `book-targets.window.txt` 222 of 222 frames exact; `MCL-STUB-107`
  lifted; design §6.30): **T5 done.** **T6** (the other visit windows) **cut at its start with
  the user** 2026-12-16 by window, the four the town shares first (the queue's T6): T6a the
  Shipyard's boat dialog, T6b the University, T6c the map Tavern, T6d the market, T6e the Hill
  Fort, T6f the Altar of Sacrifice. **T6a and T6b done** 2026-12-16 (taken together by the user,
  branch `map-client/e24-m6-t6ab`; `h3_ui::shipyard`, `h3_ui::university`; MCL-Q221 (a) built,
  `cross-lane` into `h3-heroes`; design §6.31, §6.32). **T6c** (the map Tavern) cut with the user
  at its start 2026-12-17 (MCL-Q222): **T6c1 done** 2026-12-17 (branch `map-client/e24-m6-t6c1`,
  `cross-lane`): T6c1a the engine's rumours (the user's choice: modelled now; `h3_game::rumour`,
  GAM-RUM-001 to -005, `GameQuery::Rumour` **protocol v149**, game state hash **v51**, map import
  v41, adventure part v37, `StreamId::RUMOURS` by the shared #1726; MCL-Q223: the original's three
  skews fixed in both rulesets, the Grail's terrain told; `TWN-STUB-25` lifted; four week-step
  benches re-baselined, +4 to +9.5 %: the leaders' guild values; design §6.33) and T6c1b the dialog
  (`h3_ui::tavern`, `h3_map_view::tavern`, `hero::tavern` with `Screen::view_only`, `h3map.py
  tavern`, `TAVERN.BIK` on its measured clock; thirteen recordings exact twice; the town's visitor
  case a parameter for M7, sub2 told; MCL-Q224, MCL-Q225 answered (b) for play; design §6.34).
  **T6c2** (the map Tavern in play) cut with the user at its start 2026-12-17, the guild's button
  the seam (the queue's entry): **T6c2a done** 2026-12-17 (the dialog in play: `crate::tavern_play`
  mirroring the University's, the rumour by `GameQuery::Rumour` through `Session::rumour`,
  `TAVERN.BIK` on its clock, the held view-only hero screen, Recruit → `TavernAnswer::Hire` with
  the hired hero told to the map through `Closing::after`, Cancel → `Close`, the fixed profile
  for MCL-Q224 and MCL-Q225; the guild's button `MCL-STUB-110`; `tavern.window.txt` exact; design
  §6.35). **T6c2b done** 2026-12-17 (the guild's button at level 0: `Session::thieves_guild` by
  `GameQuery::ThievesGuild`, sub2's guild window made session-less (`thieves_play::Guild`) and
  hosted over the dialog with the clip paused, the level-0 still from a map Tavern exact twice,
  `MCL-STUB-110` lifted, `tavern.window.txt` exact; design §6.36): **T6c done.** With it the
  inbox's reading of a right press with an artifact held in the hero screen: the original does not
  abort the move, **MCL-Q226 answered (a): kept** (design §6.12). **T6d** (the market) cut with
  the user at its start 2026-12-17 **by map object** (the queue's T6 entry): **T6d1 done**
  2026-12-18 (the Trading Post: `h3_ui::market` with the frame and screens 0 and 1, the kind and
  its screens parameters for T6d2, T6d3 and M7's kind 0; `h3_map_view::market` laying out the
  engine's lots, the bar counting lots either way; `Notice::Trade` hosted by `crate::market_play`,
  `Notice::Market` left for the Black Market and the Freelancer's Guild; Max drawn with
  `TPMrkB.def`'s frames by name (`batch::FRAMES_BY_NAME`); 47 recordings exact twice,
  `market.window.txt` exact; design §6.37). **T6d2 done** 2026-12-21 (taken whole by the user:
  the Freelancer's Guild, screen 4 in `h3_ui::market` (`Screen::Sell`, the hero's army and its
  lots, kind 0's buttons 16 and 17 for M7's town guild); `h3_map_view::market` with the
  creatures' numbers (`market::Numbers`); a slot's right press its creature dialog held;
  `MarketAnswer::Sell` through `crate::market_play` on `Notice::Trade`, `Notice::Market` left for
  the Black Market; no engine change, no question; 38 recordings exact twice,
  `guild.window.txt` exact; design §6.38). **T6d3** cut by the user at its start 2026-12-21 by
  screen: **T6d3a done** 2026-12-21 (the Black Market: screen 2 in `h3_ui::market` with the stock
  and its prices, the town's Artifact Merchants' parameters for M7; `MarketAnswer::Buy` through
  `crate::market_play` on `Notice::Trade`, an entry's right press its artifact's box held; no map
  market left on `Notice::Market`; MCL-Q227 answered (a): a refused purchase leaves the window as
  it was; the purchase's SoD combination question `MCL-STUB-111`; 28 recordings exact twice,
  `black.window.txt` exact; design §6.39). **T6d3b done** 2026-12-21 (screen 3, a town's
  artifact sale: `Screen::SellArtifact` in `h3_ui::market`, laid out by `h3_map_view::market` from
  `artifact_sales` and the hero's worn positions (`hero::engine_worn`); T-20 the place shown in
  play, the original's labels under `Bugs::Original`; MCL-Q228 (a): SoD's fifth misc position not
  shown; 47 recordings exact twice from a Dungeon's Marketplace (`market-merchants`); `MCL-STUB-7`
  narrowed to a window with no screens; design §6.40): **T6d done**. **Next: T6e** the Hill Fort
  (offer a cut at its start if it grows). Left for M7 (sub2's inbox): a Conflux's Marketplace has
  no button 18 in the original, ours shows it.

## Inbox (done by T6g, 2026-12-22)

- 2026-12-21 (the adventure lane, E12 T35, `adventure/e12-t35`, `cross-lane` with the user's
  consent (E12 decision 79); **for you when you build the view of the world (`MCL-STUB-109`);
  nothing to change now**): ADV-QUIRK-88 (`quirk.adventure.world_view_hero_hides_object`,
  fix-optional). Under `faithful` (on) a `WorldViewed` view's `sights` hold at most one a tile: a
  hero stands for its tile and hides the object beneath (the original's, D-99). Under
  `strict-fixed` (off) a hero's tile may hold two sights, the object's (a mine, a town) then the
  hero's, in that order (VCMI's object list): a drawing keyed by tile must not assume one sight
  a tile. The wire's shape is unchanged (v147).

- 2026-12-17 (the adventure lane, E12 T34b, `adventure/e12-t34b`, `cross-lane` server; **for
  you to build: the view of the world**): **protocol v147**. View Earth and View Air are cast:
  listed, accepted without a target at their cost, and each tells its caster's owner alone
  `AdventureEvent::WorldViewed { hero, spell: WorldSpell, mastery, view: WorldView }` after its
  `SpellCast` (ADV-INF-010, -011). The view (`wire::game::world`) holds only what the viewer's
  team has not explored: `sights` (a symbol a tile: `SightKind::Pile`, `Mine` with their
  resource, `AbandonedMine` (the original's wood-pile symbol, `ADV-QUIRK-87`), `Artifact`, `Hero`,
  `Town`, each with its owner's colour or none); at Expert View Earth `grounds`/`ground` (each
  unexplored tile's terrain, road and river, packed as the views' tiles) and `flat` (the flat
  objects by type, anchor and masks); and `pictures: WorldPictures` when the session has the
  map's pictures (each shown tile's record whole in `palette`/`tiles`, the decoration standing
  there and the flat objects of the file in `objects` with their `templates`, in the map's
  order), kept by nobody. Nothing lasts: the fold changes nothing. The original's screen
  (`view_world_draw` 0x5FC4C0, E12-log T34a): black, then the explored map as usual and the shown
  ground, then the symbols (`VWsymbol.def`). Lifts `MCL-STUB-109` (play's notice); the minimap
  once after with the mines, heroes and towns (design note §48). Your comments naming
  `ADV-STUB-19` (`cast_play.rs`, `notice.rs`, `casts.rs`) are stale.
  *(Taken verbatim from the lane's inbox at T6d2, 2026-12-21: `MCL-STUB-109` is this
  sub-lane's; not queued yet, to plan after T6.)*

## Tasks (moved at M6 T6h, 2026-12-22)

### E24 M6 T6 — the other visit windows

- **Scope:** a Shipyard's boat (ADV-SHY-002, `AdventureCommand::BuildBoat`), a market
  (GAM-DEC-011; the inbox's E09 T58b note: a town's artifact sales), an Altar of Sacrifice with
  its level-ups drawn over it (GAM-DEC-012; the inbox's E08 T134a note), a Hill Fort
  (GAM-DEC-013, `hill_fort_dialog_proc` 0x4E8850), a University (GAM-DEC-006; the inbox's E09
  T59b1 note: a town's Magic University opens it too), a map Tavern (GAM-DEC-010,
  `map_tavern_hire` 0x4D7890); each built so that the town screen hosts the one it shares (the
  market, the Shipyard, the University, the Tavern: the parallel plan); read, recorded and
  compared. Likely cut at its start.
- **Cut at its start with the user (2026-12-16), by window, the four the town shares first (M7's
  T6e waits on them):** **T6a** the Shipyard's boat dialog (the map's and the town's:
  `shipyard_dialog_create` 0x5D1EF0, `visit_shipyard` 0x49E2E0, `town_screen_proc` 0x5D3711;
  `OfferKind::Boat` answered by `AdventureCommand::BuildBoat`, the town's `TownCommand::BuildBoat`
  hosted by M7); **T6b** the University (the map's and a Conflux's Magic University:
  `university_dialog` 0x5EF500 with its flag, `DecisionView::University`); **T6c** the map Tavern
  (the tavern dialog 0x5D7EC0 shared with the town's, its Thieves' Guild button at level 0, the
  inbox's 2026-12-10 entry); **T6d** the market (its five screens; cut again at its start);
  **T6e** the Hill Fort; **T6f** the Altar of Sacrifice with its level-ups (cut again at its
  start). Each piece read, drawn in `h3-ui` where the town shares it, recorded exact and put in
  play by one worker agent; each shared one's entry told in `../QUEUE-ARCHIVE.md`'s inbox as it merges.
  **T6a and T6b taken together** by the user for the session of 2026-12-16 (one branch,
  `map-client/e24-m6-t6ab`, two parts: the Shipyard first).
- **T6c** (the map Tavern) and **T6d** (the market): their cuts and pieces in full in
  `QUEUE-ARCHIVE.md` ("Tasks (moved at M6 T6e, 2026-12-22)").
- **From T6e on in parallel** (the user's instruction of 2026-12-21): one builder and one branch a
  task, each with its own ids (the HANDOFF), an integrator merging them one after another. **T6e**
  the Hill Fort (`map-client/e24-m6-t6e`); **T6f** the Altar of Sacrifice with its level-ups
  (`map-client/e24-m6-t6f`). Two tasks added:
  - **T6g** (`map-client/e24-m6-t6g`, **done** 2026-12-22: design §6.46, §6.47, the log's "M6 T6g")
    the view of the world: View Earth and View Air cast from play's book
    (`AdventureEvent::WorldViewed`, protocol v147), the original's screen read, drawn, recorded and
    played in place of `Notice::World`; `MCL-STUB-109` lifted, `-120` and `-121` new.
  - **T6h** (`map-client/e24-m6-t6h`) the combination's question after a gain (a purchase, a
    pickup, a reward: `MCL-STUB-111`) and the right presses over the army dialog's creature dialog
    (`MCL-STUB-101`).
- **Acceptance:** each in play in place of its notice (`MCL-STUB-7` lifted when none is left of
  M6's); their recordings exact; each shared one's entry told in `../QUEUE-ARCHIVE.md`'s inbox.
- **Depends on:** T1, T2 (done). **Status:** **T6a and T6b done** 2026-12-16 (design §6.31,
  §6.32; the log's "M6 T6a", "M6 T6b"; MCL-Q221 answered (a) and built); **T6c1 done**
  2026-12-17 (design §6.33, §6.34); **T6c2 done** 2026-12-17 (T6c2a, T6c2b; design §6.35,
  §6.36): **T6c done**; **T6d1 done** 2026-12-18 (`map-client/e24-m6-t6d1`: the Trading Post;
  design §6.37, the log's "M6 T6d1"); **T6d2 done** 2026-12-21 (`map-client/e24-m6-t6d2`: the
  Freelancer's Guild; design §6.38, the log's "M6 T6d2"); **T6d3a done** 2026-12-21
  (`map-client/e24-m6-t6d3a`: the Black Market's screen 2; design §6.39, the log's "M6 T6d3a";
  MCL-Q227 answered (a), `MCL-STUB-111` the purchase's combination question); **T6d3b done**
  2026-12-21 (`map-client/e24-m6-t6d3b`: the town's screen 3, an artifact sale, read, drawn and
  recorded from a Dungeon for M7; design §6.40, the log's "M6 T6d3b"; MCL-Q228 answered (a)):
  **T6d done**; **T6e done** 2026-12-22 (the Hill Fort; design §6.41, the log's "M6 T6e"; MCL-Q229
  to MCL-Q231 answered (b)); **T6g done** 2026-12-22 (the view of the world; MCL-Q245 to MCL-Q248
  answered as built, MCL-Q249 (b) queued below); **T6f done** 2026-12-22 (the Altar; design §6.43
  to §6.45, the log's "M6 T6f"; MCL-Q235 to MCL-Q239 answered and built; `MCL-STUB-115` new);
  **T6h done** 2026-12-22 (the combination's question after a gain and the creature dialog's right
  presses; design §6.48, §6.49, the log's "M6 T6h"; `MCL-STUB-111` and `-101` lifted, `-125` and
  `-126` new; MCL-Q255 answered (a), as built): **T6 done.**

## Moved at M6 T8 (2026-12-22)

### E24 M6 T7 — a whole game

- **Scope:** a hot-seat game that opens each of M6's windows through play, headless by a script
  and in the window by hand (as M5 T7: `h3_map_client::script`, `play --by-hand`), every command
  the engine's.
- **Acceptance:** the exit's game (the epic's M6 section).
- **Depends on:** T1 to T6 (done). **Status:** **done** 2026-12-22 (`map-client/e24-m6-t7`: T7a the
  script, T7b by hand in the window; design §6.55, the log's "M6 T7a" and "M6 T7b").

- 2026-12-22 (this lane, E24 M8 T9 fm2, **#1770**; **for `map-client-sub1`, with M6's closure**): the
  review's R4-4 (what is open as the viewer's own time runs out) is not fixed on M8's side: your
  `f8b1e8bba` (`map-client/e24-m6-t8-host`) fixes it whole (`dialogs::Attended`), the town screen, the
  hero screen and the host's dialogs too; it closes M8's finding when it merges. A trial merge of
  that branch with B conflicts in five files: `play.rs` (keep both mod lines), `play/tests/town.rs`
  (`with_drawn` as the base, `with_game` on it), `town_play.rs`'s `tick` (yours, with its tavern pass
  and fm2's `list_moved` check kept), `h3-map-view`'s `timeline/tests.rs` and `docs/stubs.toml`.
  *(Closed by M6's closure, T8, 2026-12-22.)*

### The profiles' next pass — MCL-Q249 (b)

- **Scope:** under `strict-fixed` (without `ADV-QUIRK-88`) the view of the world shows an explored
  tile's object and the hero over it both, as it does an unexplored one's: the window is given the
  game's profile (`GameManifest::profile`'s quirks) and play's own sights keep the object's symbol
  under the hero's. Where: `h3_map_view::world` (`world::told` and the sights of the viewer's own
  view), `crate::world_play` (`Hosted::open`); design-m6 §6.47.
- **Acceptance:** tested in both profiles; `faithful` unchanged (`h3map.py world --drawn` the same).
- **Depends on:** T6g. **Status:** done 2026-12-23 at T9 (`map-client/e24-m6-t9-rest2`).

### E24 M6 T9, the second pull request — the facts, the chat

- **Scope:** what T9 left to an engine or wire change the user agreed to (2026-12-22), and the exchange screen's
  chat, joined with what else of the review list was open (`map-client/e24-m6-t9-second`, protocol v166): all
  built but `MCL-STUB-142`, which waits for MCL-Q264 (`map-client/e24-m6-t9-swap`) and leaves this pull request.
  T9's five joined parts: done 2026-12-23 (the log's "M6 T9" entries).
- **Acceptance:** each as the original's, its stub gone; `h3map.py drawn` unchanged but where it says so.
- **Depends on:** `map-client/e24-m6-t9`. **Status:** done 2026-12-23 (the gates in the log).

### E24 M6 T9's rest — a drop onto a combination with both backpacks full, the network host's start question

- **Scope:** the original's swap with nothing lost: the artifact on, the combination on the cursor until it has a place,
  nothing sent before: one engine command, all of it or none, the read with the same list, the replay format's step
  (`MCL-STUB-142`, MCL-Q264). The wire tells a new game's artifact bonus's owner which artifact it was, so that a
  network game's host is asked (`MCL-STUB-148`, MCL-Q265 (1)). Both on `map-client/e24-m6-t9-swap`, which holds a draft
  of the read, not built.
- **Acceptance:** both backpacks at 64: the drop, the combination to each place the original lights, back onto its
  position, every close, the turn's time running out with it held, a refusal leaving both heroes as they were.
- **Depends on:** `map-client/e24-m6-t9-second`. **Status:** done 2026-12-23 (design-m6 §6.68, §6.69; protocol v167).
