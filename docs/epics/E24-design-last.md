# E24 design notes, the last task

Working detail of E24's last task (`docs/epics/E24-map-client.md`, "The last task"; the sub-lane
`map-client-sub1`): its code readings, formats and layouts, as section 9 of E24's design notes. The conventions of
[`E24-design.md`](E24-design.md) hold (its addresses, the manager, each reading compared with VCMI 1.7.5 and
confirmed by captures); decisions live in the epic file, done tasks in full in [`E24-log-last.md`](E24-log-last.md).
Each increment L<n> has the sections §9.<n>0 to §9.<n>9 (L1: §9.10 to §9.19; L12: §9.120 to §9.129), under its heading.

## L1 — The visits that tell nothing (§9.10 to §9.19)

A visit's way of telling is **one**: the engine's events and the visitor's own view (`engine::Visit`) are read by the
object's class into a find, a question or a fight (`engine::visits::told`), laid out as boxes and gains
(`Painter::record_finds`, `timeline::Found`), and played by the loop at the walk's end. §9.14 says how to add to it.

### §9.10 The safety net: a visit's end shows the engine's treasury

- **Read.** `visit_and_update` 0x4AAAA0 ends every human's visit with `minimap_redraw`, both lists,
  `status_window_choose` and `resource_bar_update` (1, 1): whatever a handler gave, the bar is right after it.
- **Built.** Play's host tells the view's loop the viewer's treasury after every reply
  (`h3_map_client::purse::Purse`; `reach::Hosted::treasury`, from the asking question's millisecond on, so that the
  headless loop plays the same); `Loop::visit_redraws` shows the last told (`Loop::purse`), after a visit that tells no find
  too. Before a box's OK the bar stands as the original's. The viewer's own treasury alone: the session's view knows no other.
- A find with no box, and an object only taken (`visits::Told::Taken`), show what their events gave (`visits::given`:
  resources, skills, spell points against what the hero held) in place of dropping it.
- Play's report holds the bar against the treasury each time the map comes to rest after a new one (`Purse::rest`).

### §9.11 The objects that give what they hold, and the Scholar

`finds::gifts`: `Gift` (class, artifact or scroll's spell, resources) and `Lesson`. The box is the handler's: the artifact's
picture (type 8, a scroll's spell type 9) before the resources' (their own types; a Sea Chest's gold beside an artifact type
36). In play what was given is the visit's events; nothing given is told by the object taken, `ObjectEmpty`, or the
visitor's view knowing the object emptied.

| Class | Handler | ADVEVENT |
|---|---|---|
| 109 Water Wheel | 0x4A7DE0 | 164, empty 165 |
| 55 Mystical Garden | 0x4A3BC0 | 92, empty 93 |
| 39 Lean-to | 0x4A31A0 | 64, empty 65 |
| 105 Wagon | 0x4A69B0 | 154, an artifact 155, empty 156 |
| 12 Campfire | 0x4A1120 | 23 |
| 29 Flotsam | 0x4A2230 | 52 to 54 by the amount, empty 51 |
| 82 Sea Chest | 0x4A5030 | 118, with an artifact 117, empty 116 |
| 86 Shipwreck Survivor | 0x4A52A0 | 125, a full backpack 126 |
| 93 Spell Scroll | 0x4A5EA0 | 135 |
| 101 treasure chest's artifact | 0x4A6520 | 145 |
| 22 Corpse | 0x4A5480 | 37 and the artifact's name, empty 38; a full backpack GENRLTXT 47 with 1 000 gold |
| 81 Scholar | 0x4A4DC0 | 115 with the lesson's picture |
| 5, 93 with a full backpack | 0x49F7E0, 0x4A5EA0 | 2, the object stays |

**From the recordings** (`find-pickups`, `find-full`, `find-full-sea`): a Campfire's box shows the gold first (0x4A1161), then
the resource; what a taken object gives stands on the resource bar at its box's close, before its dissolve (`give_resource`
0x4E3600 draws the bar; `Loop::found_done`); a Corpse visited again from beside tells its empty box; the hero is drawn turned to
the object before the box opens (`visit_from_neighbour` 0x480240's `view_draw_here`, `view_show_step`; `Loop::beside_start`: seen
only where the step before left the view on the hero). A Scholar's spell or skill the hero cannot take becomes the word's primary
skill (0x4A4ECF; the engine's in play).

The full backpack in play is a visit from beside such an object with no event, no question and no battle: the engine's one
reason to leave it.

### §9.12 What a visit teaches: the Shrines, the Witch Hut, the Magic Well

- **Shrine** (88 to 90, `visit_shrine` 0x4A5610): ADVEVENT 127 to 129 by the level, then 174 known, 131 no Spell Book worn,
  130 above the hero's Wisdom, tested in that order. **Witch Hut** (113, 0x4A8080): 171, 172 known, 173 eight skills, 190
  nothing to teach. **Magic Well** (49, 0x4A3730): 77, 78 today already, 79 full; both lists after 77 and 79.
- In play a refusal has no event of its own: the object's spell or skill is what the visitor's view knows after the visit
  (`Held::taught`, `engine::played::taught`, by the object whose mask the walk's last tile is in), the reason by the hero's own
  details (`Held::knows_spell`, `knows_skill`, `book`). It needs the engine to tell the visitor what it learned (L5's
  `ObjectKnown`): without it nothing is told, never a guess.
- A Shrine with no spell to give tells nothing here (the original's box names a spell it does not have).

### §9.13 The recordings' facts

Recordings take a find's facts from the live part at 0 (`Find::of` and its words). New: a visit's `word` in a situation
(`VisitSpec::word`), a scroll's `spell`, `[hover]`'s `refused` (`[[object, 1 no book, 2 Wisdom, 3 eight skills]]`) and
`full_backpack`; `prisons` and an object's `level` in a situation; and two tables the harness writes where they happen:
`[[leap]]` (`to`, `revealed`, `army`) and `[[freed]]` (`hero`, `id`, `own_name`, `kingdom`), read by `timeline::Took::read`.

### §9.14 The way of telling (for the next builder)

1. **Read the visit**: `engine::played` keeps each visit's events, answers, battle and the hero as it stood before
   (`Held`). A fact the events lack comes from the view, before or after; add it to `Held`, never a rule of the client's.
2. **Name it**: a class's arm in `visits::shown` gives `Told::Find { find, gain, taken, flag }`. A find's box is
   `finds::Find::told` (text key and pictures); a box of its text alone is one more `finds::plain::Plain`.
3. **What it changes besides** (a town taken, a hero freed, a jump) goes beside the finds by its walk: `timeline::Took`,
   filled by `engine::played`, applied by the loop where the handler does (`Loop::found_done`, `take_then`).
4. **Its end** is `Loop::visit_redraws`: the treasury is right there by itself. A battle's rest (L4) ends the same way.
5. **A recording's twin**: the class in `finds::CLASSES` with its reading in `Find::of`, a situation and a sequence.

### §9.15 The marks the mouse-over shows (`MCL-STUB-23`, `-25` lifted)

- With each reach the host gives where a hero stands comes what the engine's view holds of the objects with that hero selected
  (`engine::learnt`: every mark by its rule, the contents; `Hosted::hints`), laid over the start's by `Hover::learn`. So an
  asked object's mark, a Keymaster's Tent's key, a once-mark a battle dropped, another hero's marks and a Shrine's spell are
  the engine's at once, a hot seat's as a server's. Between two reaches a find's own mark shows as before (`Hover::mark`).
- With a town selected a mark a hero keeps is not shown (`Hint::unselected`; design §4.11).
- A mine's or a bank's guards follow `GuardsChanged` (`Sighted::guards`, `Hover::guards`), so a mine whose guards were beaten
  sounds `flagmine.wav` at a revisit.

### §9.16 The boxes of their text alone, and the Prison

`finds::plain`: the Prison (62, `visit_prison` 0x4A3EB0: ADVEVENT 102 freed, 103 eight heroes, 104 the prisoner gone), a
Whirlpool's losses (111, `whirlpool_losses` 0x4ACAA0: 168), a one-way monolith's exit (44: 70), a Subterranean Gate without a
pair (103: 153).

The freed hero (`Took::freed`, `engine::after::freed`: the hero come and the kingdom's list, from the views before and after
the visit): after 102's OK the view is drawn, the Prison taken off, the hero put on its entrance facing right, last in the list,
the view drawn again and dissolved between the two with a pickup's sound; then the hero list drawn and the whole screen shown
(`Then::Freed`). The window notes it for its walks (`note_freed`).

### §9.17 The viewer's own hero put elsewhere (monolith, gate, Whirlpool)

- **Found.** Before L1 play showed no such jump: the hero stayed on the entrance and its next walk was refused
  (`NotNeighbour`), checked with the base's client on a two-monolith map.
- **Read.** `visit_monolith_one_way` 0x4A8230 and `_two_way` 0x4A8390 (after `hero_walk_end`), the gate 0x4AA35E and the
  Whirlpool 0x4A95A5 call `hero_relocate` 0x41D930 with the exit and 0, 1, 0, as Town Portal does; the sound `telptout.wav`
  for a monolith, none for the two others. A monolith without a free exit tells nothing.
- **Built.** The exit is the engine's `HeroTeleported` (`Took::leaps`); `timeline::leaps` holds the drawing Town Portal, Dimension
  Door and the jump share: the view on the hero, the path cancelled, the hero and the view on the exit (the level's button
  with it), the tiles shown there, the view's rectangle dissolved in, the wait for the sound (`Hosted::leaps`), the landing's
  tail, then the visit's end. A Whirlpool's box and its losses (`visits::whirlpool`) come first.
- **An exit another hero stands on** (`visit_hero` 0x4A2800 from the entrance, then `hero_relocate` where the mover still
  stands): the meeting's window or the battle first (`paint::placed` on the exit's hero), the beaten hero dissolved off the
  exit, then the jump (`Loop::visited`, `defender_hero`). A Whirlpool's box before such a battle is missing (`MCL-STUB-155`).
  The walk ends on the entrance first (`visits::lay`: such a meeting or fight blocks nothing), where the hero stays after a meeting
  with an own hero on a gate's other end (0x4AA4A6: no gate, no relocation).
- **The exit's land** is shown before the dissolve (0x41DBE7 before 0x41DC37): the walk's own reveal, or, with no walk under way any
  more (a battle's end, Space), the reveal after the `HeroTeleported` (`Leap::revealed`, `Leap::sighted`).
- **Input given in the dissolve before a jump** (a guard's, a beaten hero's) waits for the jump's end too (`Loop::resume`): the
  original reads none before `hero_relocate` returns.
- **A monster's zone on a teleporter's entrance** (a guarded monolith): the battle told on the monster, as where a walk stops on
  the lawn (`paint::placed`), its dissolve, then the jump. Every other entrance in a monster's zone (a mine's, a dwelling's)
  still takes the plain cut to the battle with nothing after it on the map: the fight and the rest are L4's.
- **Space in the record player:** `Command::Visit` (a record's `Revisit`), its hero chosen, then Space; the loop tells the record's
  finds of its revisits one after another (`Loop::visit`), a walk after a jump by Space starts from the exit (`Played::sent`).
- **Checked** on the eleven golden replays of the teleporters as records (`h3-server record`, `h3-map-view record`): all 22
  views play to their end, and so do the 46 of the 21 other golden replays that hold a Space visit.

### §9.18 Sounds, and what is left

- **Sounds:** the visits' own (`visit_sound` 0x4AB410, by class, as before); a pickup's `pickup%02d.82M` where the object is
  taken (0x4A4165 the Prison's, 0x4A5208 a Sea Chest's, the Flotsam's: checked for these classes); `telptout.wav` at a
  monolith's jump (0x41DA33).
- **Left to L5:** the "already visited" boxes of the Arena, both Schools, the Tree of Knowledge and the Library's refusal, and
  the events §9.12 and the empty Corpse, Lean-to and Wagon stand on.
- A Seer's Hut's and a Quest Guard's boxes in play (`MCL-STUB-154`) came with L9b (§9.96 to §9.98).
- **Left:** the box before a battle on a Whirlpool's exit (`MCL-STUB-155`).

## L2 — The computers play in a local game (§9.20 to §9.29)

### 9.20 The computers hosted (`MCL-STUB-5` lifted)

**Who plays.** Every colour no human holds, and the unowned side of a battle (`Seat::Neutral`), is the engine's
computer player's: one `h3_sim::computer::Host` for the game's life (`h3-map-client`'s `host/table.rs`,
`Table::computers`), all its seats in one variant (AI-Q22, AI-Q90): the fair one, the default, or the faithful one.
The table asks it for its next command (`Host::next`: a battle side it owns first, then each colour's turn or open
decision) after every command of a human's, applies it through the session as that player's (`GameSession::play`) or
the system's, and asks again until a human is to move (`Table::run`). A command the game refuses, or a computer that
may act and gives none (neither is expected, ADR-0030 point 3): its decision's default answer, else its End Turn, a line
on standard error. Auto Combat for a human's side stays the client's own (`Table::auto`).

**Told to nobody.** The session tells the computers' colours nothing (`GameSession::unwatched`, new, `h3-protocol`): no
frame of theirs is made and no record kept, so a command costs what the humans are told, and a long game keeps no
computer's record in memory. `Seats` has no view of theirs; whose turn runs is read from a human's view
(`Seats::computer_acts`).

**The streams.** The computers' draws are never the game's. `Host::reseed` (new, `h3-sim`) begins every hosted stream
anew under a seed, memories kept; the table does it after each command of a human's (and each turn the clock ends) with
the game's seed and the number of the commands the game accepted (`computers::seeded`). A game loaded has the same
number, so a save needs no stream's place (`h3_kernel::Rng` tells none) and the loaded game's computers draw what the
saved one's would have.

**Nobody** (`computers::By::Nobody`, the harness's `--computers idle`): each computer's turn ended at once and its sides
by the faithful battle AI on the host's old stream, as before this increment, byte for byte: the scripted games kept since
E24 M5 show the humans' screens alone and stay as they were. `play::begin` makes such a game, the shell's replays too.

**The variant's home** (*provisional*, for the user's review list): the settings file's table `[game]`,
`computer = "fair"` or `"faithful"`, written by hand; no control on the original's screens. Read at Begin
(`h3-client`'s `shell::computers`), it is the game's from then on (`play::Game::computers`): Restart keeps it, a save
holds it, a loaded game plays its save's whatever the file says since.

### 9.21 Off the window's loop

A computer's turn takes 50 to 300 ms and up to a second, so it is worked out on a thread of play's
(`std::thread::scope` around the whole of play: `play::play`, `h3-map-view play`). `Local::settle` plays what follows a
human's command in the call; once a computer's turn runs with no battle of a human's open on the screen
(`Table::thinks`) it hands the whole table, session and computers, to a thread (`host/away.rs`, `Away::send`), which runs
the same `Table::run` and sends what each command told. The loop takes it at its passes (each 10 ms while it waits,
`Away::take`) and has the table back when a human is to move. Meanwhile:

- a query (`Host::send`) waits and is answered once the game is back (`Host::answers`), as a server's;
- a call that needs the game (a command, Save, the system options' Restart, play's end) has it back first, between two
  commands (`Local::here`), and the computers go on at the next pass;
- the clock's readings do nothing: play holds the session's clock from End Turn to the next turn's timer (`Kept::hold`,
  as before), so no computer's turn is ever cut by a turn's duration;
- play left (the window closed) stops the thread after the command it is at.

**Two stands of the loop found by measuring** (the view's report tells, since here: how long each wait was and the longest
the loop worked in one stretch without asking for input, `window/thinking.rs`):

- *The look ahead.* After each change the window looks for the map's next one up to ten minutes on, a millisecond of the
  timeline at a time. On a computer's turn with nothing in sight the map stands still, so the look ran to its end: 0.7 s on
  a middle map, 1.1 s on the largest, longer than the computers took. A view that waits looks half a second ahead at a
  time (`window/ahead.rs`; a server's too); since L3 and L11 all of play does (§9.117).
- *Save.* Its screen had the engine run the whole game again, twice, for a replay the host already holds. With idle computers
  that was nothing; against seven computers a game has some 200 commands a day. Play now hands Save the host's journal and
  state (`Dialogs::save_standing`, `play::Standing`). The load still runs them again, under its loading screen.

On the thread or in the call the game is the same, however often it is had back: the streams begin anew at a human's
commands alone (tests `the_computers_play_their_turns_the_same_on_a_thread_and_in_the_call`).

**A computer of an earlier colour than every human's plays first** (the engine's one colour order, GAM-TRN-001; the original
plays every human before every computer: a known difference the user keeps, 2026-12-29, `MCL-QUIRK-126`). The game then opens on
the first human's view, waiting through that turn; in a hot seat covered first ("<name>'s turn", `paint::play_seat`), so that no
other human at the screen sees his map, his own turn after it uncovered (`paint::covered_first`). The machine's Quick Combat is the one command play gives at a start; it
goes to the game before the thread is first begun (`HotSeat::start_on`): given as play begins, it fell between two commands the
clock chose, began the streams anew there, and the same seed gave different games (the review's R-l2-1; test
`quick_combat_at_the_start_comes_before_a_computer_that_plays_first`). What a player does during a computer's turn (Quick Combat
changed in the system options) still falls where he does it: it is in the game's replay at its place.

### 9.22 The seam, for L6, L7 and CLT-S2

- **The host's seam** is `h3_map_client::host`: `Local` (what the seats call, the trait `Host`) over `Table` (the game) and
  `Away` (its thread). What a computer does is a list of `Told::Frame`s in the order it did it, a command's at a time;
  nothing tells the window how long a command took. L6's facts (the level of the glass, which hero is chosen) come as
  events in those frames, as a server's do. L7: a walk streamed step by step (`Decision::Walk`) is the acting player's
  open decision; a computer's walks are single commands (`Variant::choose` gives `MoveHero`), so `Table::step` needs
  nothing for them.
- **The view waits as a server's** (design-m8 §8.20): `Session::end_turn` answers `Ended::Waits` when a computer's turn
  follows, `Session::waited` then `Grew` (more told: the record's turns read again and grafted on), `Again` (the viewer's
  next turn) or, new, `Passed`: another human's of the hot seat, the view left once what came before it was shown. The
  difference from a server's is `Hosted::others`, none here: the view follows the computers, shield and busy cursor as the
  original's (§8.64's row "a single game").
- **CLT-S2:** `play::Game::computers` and `save::Save::computers` are all a load needs; a colour that changes hands takes
  no memory with it (`Computers::memories` is by colour: drop the entry of a colour a human takes; one a human leaves has
  none and begins afresh).

### 9.23 A computer's attack on a human (`MCL-STUB-13` lifted)

Read before (§5.34, M5 T6b): the cover and its box (GENRLTXT 48, "Town" 49, "Hero" 50, "garrison" 430) only with
`begin_humans` above 1 (0x4CA843), a shown battle and a human here attacked by a computer. So a game of one human shows
none, whatever the row GAM-1-8 of the survey says of a siege: the box is a hot seat's, a siege's and a hero's alike.

- **The viewer attacked:** the battle told with its attacker's walk, laid as a server's (`Painter::live_defends`), handed
  over at the switch, the human's side its own: Auto Combat, Quick Combat, the result window, the level-ups, the beaten
  hero's leave, the computer's turn on (design-m8 §8.36's path, now a local game's too).
- **Another human of the hot seat attacked:** the screen is the last human's (`shown_player`), the battle the attacked
  one's. The engine tells a battle to its sides alone, so the shown human's record lacks it: the seats keep each attack
  (`hot_seat::Attack`) by its command's number and put its `BattleStarted` and `BattleEnded` into the copy of the record the
  view reads (`Seats::others_attacked`; the kept record stays the session's). **The number is the session's**
  (`GameOutbound::command`, the host's alone: no player is told it), never a count of a player's messages: one who sees nothing
  of a walk's step is told nothing of it (§9.71, L7), so two humans' counts part with the first walk (R-join-1; `Seats::told_by`
  for L11's gifts to an ally's hero alike). A command the shown human was not told of has its event put behind his last message
  before it. Its battle seat, hidden battle's question and
  level-up are the attacked human's (`Seats::fought_as`, `Viewed::fighter`, `Viewed::held_other`), and so is the record a
  hidden battle's boxes are laid out from (`Session::fought`; the shown human's has no snapshot of it).
- **Two humans of a hot seat in a hidden battle** (Quick Combat, one attacks the other in his own turn): the question is that human's
  whose side is to act (`Seats::hidden_asks`), its text from his record (`Session::asked_in`), its answer his; the result
  window and the boxes after it stay the viewer's (R-join-3).
- **The box** in a hot seat (`Painter::attack_box`): the attacked human's name and crest, framed in the highest human's
  colours, the word by the engine's facts (`hot_seat::attacked`: a town of its at the battle's tile, but a visitor before a
  garrison's hero, fought alone, "Hero").
- **The battle's colours** in a hot seat, its result window's and a hidden one's boxes' too: the highest human's
  (`window::viewing`; `viewing_player` 0x4CEA20, recorded: `seat-defend-hero`), whoever fights.
- **The level-ups** after it are asked of the host under a key of the battle's own (`defend::defended_key`), not of a hero of
  the view's, whose answers to the same level would else be taken for theirs.
- **The view** goes to nothing that is attacked on this machine (`Defend::at` none; `network_battle` alone selects it).
- **A combination** the beaten attacker's artifacts complete is asked of whoever fought, assembled as its own turn begins
  (`MCL-STUB-157`).
- **ADV-QUIRK-62** (a human defeated in its own turn keeps its map with End Turn alone) stands since E24 M8 T8b
  (`play/leave.rs`, `Leaving::Out`).

### 9.24 The save

`[save]` gains `computer` (`"fair"`, `"faithful"`; `"idle"` the harness's) and a `[[save.computers]]` a computer: its
`colour` and its `memory`, `Memory::encode`'s bytes in hexadecimal. The version stays 2: a file without them loads with the
fair player and no memories; a memory of another encoding version begins afresh (ADR-0030 point 5). Test:
`a_loaded_game_s_computers_go_on_as_the_saved_one_s` (saved on day 5, both play three days on: the same commands and hash).

### 9.25 The music

Nothing new was needed (§5.48's reading stands): each computer's turn asks for one of `AITheme0` to `2`
(`Loop::others_sound`, 0x4C7542), the map's sounds silent through it (§8.53), after a battle again (0x4AE8D8), and the
human's start asks for the terrain's track (`Loop::own_sound`). Since the computers take their time the music falls and
comes back around a single game's new day as the original's does.

**Sounds:** none new. `next_player_turn` 0x4C7542 and `computer_turn_music` 0x4C6FB6 (the ledger's rows, built) are now
heard in play; a hot seat's attack plays the cover's `NewWeek.wav` (0x4CA8D7, built).

## L3 — The right mouse button on the adventure screen (§9.30 to §9.39)

The press, the held box and the popups of monsters and heroes are M6's (§6.58); this increment adds every other
right press of the adventure screen (`MCL-STUB-146`) and the level-up offer's. *Provisional* is the inner
structure alone.

## 9.30 What a right press shows, and every text of it

**The path of the press.** `adventure_manager_procedure` 0x4089D3: a control's message 0x200, subtype 0xE, with the
right button's flag (+0xC, 0x200) goes to `panel_right_click` 0x402E70 first; only where that returns 0 to
`adventure_click` 0x4097E0. No test of whose turn it is on either: every press works on any player's turn.

| Under the mouse (the dialog's item) | Shown | Where |
|---|---|---|
| a hero list's portrait 15 to 19, or the hidden frame over it 39 to 43 | the slot's hero's quick view (`hero_popup` with its last argument 0: without a shadow); an empty slot nothing | centred on (508, the item's top + half its height), kept on the screen |
| a town list's picture 32 to 36 | the slot's town's quick view (`town_popup`, the same) | the same |
| every other item with a pair of texts (`panel_hint_index` 0x402C50) | the pair's second text, Help.txt's record 291 + n, column 1 (`map-help.<n>`) | style 4, at (592 − w, (600 − h) / 2 − 10) |
| the status window's items 2000 to 2200 | GENRLTXT 110 | style 4, centred on the screen |
| the map (item 0) | the tile's (`tile_click_path` 0x40A5D0's right branch) | by the cell |

- The pairs: the minimap 0, the rim (the area 2) 1, the buttons 3 to 12 their id less 1, the arrows 12, 13, 15 and 16, the
  heroes' movement and mana bars 20 to 29 14, the bar's amounts and their pictures' areas 18 to 24, the date 25. A disabled
  button tells its text too (its state's bit 8 is not tested). The minimap's own right branch (0x40A0D8, GENRLTXT 55)
  is never reached: its pair 0 is taken first.
- **Nothing** over an empty slot's portrait, picture or bars, over the status bar (pair 26: the chat's edit 38 lies over
  it and takes no right press) and over the frame's own pictures. All recorded (`popup-panels`).

**A tile** (`tile_click_path`): off the map the whole click is dropped (0x40A610), so the text's own case of it
(GENRLTXT 111) never shows (recorded, `popup-ground`; the first reading had it shown). Not explored: GENRLTXT 62. Else by
the class recorded at the tile, whatever part of the object lies there: 34 the hero's (the selected hero, lifted off its
tile, at the view's middle), 54 the monster's, 98 the town's, 33 the garrison's (§9.31), every other class
`object_popup_text` 0x4137C0, read whole. It tells of the hint's tile (`hint_tile` 0x40AFB0: the object's entrance) what
the hint tells, in lines of its own:

| Class | Text |
|---|---|
| 0, 3, 26, 36 (land) | the special ground's name, else the terrain's (TerrName.txt, table 0x6A5E84, `terrain-name.<n>`); where `tile_diggable` 0x4FCCF0, GENRLTXT 331 on the next line |
| a visit's bonus, its mark | "\n%s" (0x6603C0) the bonus; "\n\n%s" (0x6603C4) the mark, the tent's too; the Lean To's (39) mark alone behind a space, on the name's line (MCL-Q517) |
| an owner (dwellings, lighthouses, gates by colour …) | "\n\n" and the owner's line |
| a mine (`mine_hint_text` 0x40D670, separator "\n") | its name, its owner, its guards, a line each |
| a creature bank (16: "\n"; 24, 25, 84, 85: "\n\n") | its mark or its guards, without the hint's brackets |
| guards (`army_description_text` 0x40ABE0, its argument set) | GENRLTXT 203, then each kind once, its stacks together, by its count's size word (form 2) and plural; after the first behind ", " and 238 |
| a shrine, a Witch Hut, a Scholar's tree (what it teaches) | "\n" before what it teaches, "\n\n" before the mark |
| a Seer's Hut 0x5743E0, a Quest Guard 0x572E40 | "\n\n" and the quest's text |
| every other | its class's name |

The box has style 4 with the text at (8, 8) or beyond: x = max(32 · column, 8), y = max(32 · row, 8), moved back so that
x + w ≤ 600 and y + h ≤ 552 (0x415B25 to 0x415B70). A line of coordinates (0x415AAA) hangs on the global 0x6989C8, which
nothing sets: not built.

**Built:** `h3_map_view::popup` (`Stand`, `PopupOf`) with `popup::text` (the texts and their places), `timeline::popups`
(`Loop::popup_of`: what lies under the mouse), `hover::PanelItems` (the bar's pairs). A comparison's `[[popup]]` table
tells what memory says beside the hint's facts: `text = { diggable }`, `town`, `garrison`, `skill`, with the mouse's
`point` (`h3map.py`'s `popup_toml`).

**Sounds:** none: no popup of this section plays a sample, nor does the press.

## 9.31 A town's and a garrison's quick view by the viewer's level

`town_popup` 0x4167A0 and `garrison_popup` 0x416F80 (both read for their levels by the town and adventure lanes:
TWN-VEW-001 to -003, ADV-GAR-006): 3 for the owner's team, a hero of the viewer's with Expert Visions in reach or the
Rogue's day; else a town by the viewer's taverns, 2 with two, 1 with one, 0 with none, a neutral or enemy garrison alike.

- **`town_quick_view_create` 0x530120** (the town screen's list's dialog, 194 × 186): the picture, the name and the fort
  at every level; the hall, the garrison hero's mark, the silo and the income at 3 alone. The background in the owner's
  colours, a neutral town's in the viewer's.
- **`garrison_quick_view_create` 0x5307D0:** the same picture in a dialog of 188 × 182, recoloured for nobody: the picture
  stays loaded, so it shows the colours of the last town's quick view, the file's own (blue) before the first (recorded,
  `popup-garrison-colours`; MCL-Q518; play keeps them across its views, `Session::quick_colours`); the name
  is the class's (`object.33`, an anti-magic garrison's too) at (77, 13), 110 × 24; then the army.
- **The army** (`quick_view_army` 0x530990), packed: nothing at 0; the creatures at 1; each with its size word (form 0) at 2,
  with its count at 3. A town with a garrison hero shows that hero's.
- **The place** 0x530CA0: the middle on the cell's corner, held within 799 × 599, as a hero's (§6.58).

**Built:** `popup::towns`. **Recorded:** `popup-towns-0` to `-3`: own, ally's, enemy's and neutral towns and garrisons under
none, one and two Taverns and under Expert Visions, the lists' rows among them.

## 9.32 In play: what the engine tells, and what stays hidden

- The loop asks the host at the press (`Loop::popup_asked`), `h3_map_client::popup_play` lays it out from **the view as the
  screen shows it then**: a town's and a garrison's level and army as the view shows them; an object's hint built again from its
  view (`engine::popups::hint`, the mouse-over's facts are a turn's start's), with the lore of the hero selected now.
- **The original has one state.** Another machine's turn comes as messages that change it one after another, each as it is
  shown (`network_map_message` 0x482010: a hero's step walked, `town_change_owner`, `set_mine_owner` and the others after
  it), so a popup never tells more than the map under it. Ours is told a command whole and shows it after: at once
  since MCL-Q336, but not while a popup or a box of the viewer's holds the others' turn, nor before a battle whose turn
  has not come. `Loop::behind` names the first message whose changes the map does not show yet (each move's end carries
  its message's number, `End::message`), and the popup reads the seat's view before it (`Seats::view_before`, its record
  folded again). The engine's own answers (Visions, the dig, the guards' kinds) are the game's now: `MCL-STUB-188`.
- **A row of the town list** is its slot's town by its entrance (`TownOf::Listed`, as the town screen's `TownAsked::door`): the
  view's list may stand in another order (a town taken) or lack one (a town lost).
- **A look let go before its answer** is forgotten (`Session::forget_looks`): the next press on the tile asks again.
- **What the button holds outlasts the turn's end:** the held box's loop (`popup_run_held` 0x602A40) ends by the buttons or a
  network message, never by the time, so the expiry's box, like any box's 15 s, waits for the release.
- **One query is new:** `GameQuery::Tile { at }` → `TileGlance { diggable, guards, seer }` (ADV-INF-009, protocol v171), because the
  view held neither whether ground can be dug nor the guards' kinds (the hint alone tells one creature or none). It
  answers for explored tiles alone, every failure alike; a kind's word, never a count; a guarded pile's guards not at all
  (they are in no hint); a Seer's Hut's seer to the player whose hero visited it. Over a server the box shows once the
  answer came.
- **A quest's text** comes from the viewer's quest log (L9's `QuestLogEntry::variant`, `seer` and `hero`): the `[hover]`
  table's `quests` rows (`engine::hover::quest_row`), so the mouse-over's hint has it too. A hut whose quest is done is in no
  log and keeps its seer's name in the original (the record's bit stays): the popup shows it by the glance's `seer`
  (`engine::popups::met`), the hint by the view's `Known::Seer` (since L9b, §9.98).
- **The box shows at once.** Under a held popup nothing moves on the map, and the window, looking for its next change,
  ran the loop 600 s ahead: about a second in which it did nothing, so the box came late or not before the release (M6's
  popups too, and any dialog over a still map). L2 had it look a little ahead at a time on another player's turn
  (`window::ahead`); now all of play does, and `dialogs::host` alike. It wakes at once for a popup asked, makes the frame made ahead again, and gives the
  loop the box after the millisecond shown. An input after a long still box ran all of its time again from the last change:
  the replay keeps the loop every half second of standing still (`Replay::stands`) and goes back to the last one before it.
- **What the original's popup gives away, built as it is** (MCL-Q516): the ground over a buried event cannot be dug, so the
  missing line betrays it. The dig itself tells the same (`TWN-QUIRK-35`).
- **On another player's turn** a press works alike, and tells what the seat's own view tells (a hot seat's screen player's).

## 9.33 A level-up's offers

`level_up_dialog_proc` 0x4F9780, subtype 14 on an offer's picture or frame (2010 and 2012, 2011 and 2013): the skill's
description at the level the offer reaches (SSTRAITS.TXT's column, `secondary-skill-text.<n>`) in a box of style 4,
centred, without a picture, over the dialog; held as every popup (`popup_run_held` 0x602A40: the cursor hidden, gone at
the right button's release, or the left one's press or release, which chooses nothing).

**Built** in the three hosts of the dialog: over the map (`timeline::popups::described_act`, `Draw::described`), over the
town screen (`town_play::levels::Shown::describe`) and over the Altar of Sacrifice (`altar::LevelBox`). **Recorded:**
`level-up-help` (both offers, before and after a choice, the release by either button).

## 9.34 A message box's pictures

Each picture of a message box has a hidden frame one pixel out around it (`choice_frame_vtable` 0x63FE1C, §5.4; hidden, but
it takes the mouse in every style), whose right press is `choice_frame_popup` 0x4F0B20, read whole: a box of style 4 over the
message box, centred, by the picture's type and subtype (`message_box_picture` 0x4F4EB0's, §5.3):

| Type | Text |
|---|---|
| 0 to 6, 36: resources, gold | GENRLTXT 243 |
| 8: an artifact | its description (`artifact_description_text` 0x4DB3E0); a Spell Scroll's with its spell's picture |
| 9: a spell | its description without a school's skill (the spell table's +0x78) |
| 11 to 13, 14 to 16: luck, morale | ARRAYTXT's good, neutral and bad |
| 17, 35: experience, spell points | GENRLTXT 242, 150 |
| 20: a secondary skill | its description at its level |
| 31 to 34: a primary skill | ARRAYTXT 2 to 5 |
| 7, 10, 18, 19, 21 to 30: a crest, a creature, a town's building … | nothing |

**Built** for the boxes over the map: `h3_ui`'s `MessageBox::picture_at` (the frame under the mouse), `popup::pictures` (the
type by the picture's DEF and frame, its text), held as a level-up's offer's (§9.33). **Recorded:** `popup-box-*`.

## L4 — After a battle (§9.40 to §9.49)

`crates/h3-map-view/src/timeline/aftermath.rs` holds the one order; `engine/resume.rs`, `engine/visits.rs` and
`finds/spoils.rs` what fills it; `h3-map-client`'s `window/after.rs` play's questions after it.

### 9.40 The one order (`battle_end` 0x477470, `adventure_battle` 0x4AE2F8 on)

Read whole once, so that no caller keeps an order of its own. In the battle's screen (or, hidden, over the map):

1. the armies, the experience, the creatures raised (counted, not told), Eagle Eye's spell learnt; the beaten hero's artifacts taken
   (0x46A070) with **the question of the combination they complete**;
2. the result window; for a human winner Eagle Eye's box (0x476FE0), then the captured artifacts' (0x4772B0).

Back on the map, the hero not lifted yet (recorded, `battle-garrison`; design-m7 §7.106):

3. the attacker's level-ups (0x4AE324), then the defender's (0x4AE42C; its owner's own, the attacker waiting: 0x4AE3DA); only the
   winner has any;
4. where the winning attacker is a human here: the **creatures raised**, their `pickup%02d` sound (0x4AE56B) and box (GENRLTXT 147
   for one, 146 for more; picture type 21). 0x59A410 ends the sound as the box closes;
5. the hero **lifted and chosen again** (`mobilize_hero(0, 0, 1)`, `Loop::choose_again`): its path made again and move hero off, the
   status window with what its level-ups raised, the ambient sounds. Not before the boxes: recorded, `after-order` at 1860. For a
   winner 0x4AE8F3 does it, but a beaten hero's leaving did it before its own sound (`hero_leave_game` 0x4D9FD9), so it comes
   first in every outcome. Then the **outcome**: a beaten attacker leaves (sound and dissolve), a beaten defender leaves, a draw
   both, the attacker first (`battle_aftermath`). A town's garrison hero (kind -1) leaves with **neither sound nor dissolve**
   (0x4ACBB0 and 0x4AC930 both jump past them);
6. the **visit's own rest**, by its handler: a town taken, a garrison's owner (its flag drawn with the exchange's close:
   `battle-garrison-exchange`), a monster's treasure and removal (0x4A6B30), a guarded object's prize and removal, an event's rewards,
   a mine's flag, a bank's boxes; a reward's level-ups after its boxes;
7. what the engine asks next (a garrison's exchange, a reward's army dialog, a dwelling's hire), then the visit that goes on.

The panels show the hero with the army (and in play the spell points) the battle left it from the map's return on, before the fade
in; an artifact's skill once its object is gone. A hero met by a guard inside its step keeps its old movement bar until then
(`event_due`). Only a monster is drawn attacking.

**The hero that is lost** (`Loop::left_map`, `next_choice`; `mobilize_hero` 0x4175E0): the first hero awake that can move, else the first
town; with a town chosen already the one after it (`next_town_find` 0x4BAB40). A monster's battle, a
Pyramid's, a neutral mine's and a bank's choose twice (`monster_battle` 0x4AC917, `bank_battle_reward` 0x4ABEEA, after 0x4AE8F3), so of
two towns the second is chosen (`after-lost`); every other object's guards' (a pile's, an artifact's, a scroll's, Pandora's Box's, an
event's, a dwelling's) is `adventure_battle` itself, one choice (`timeline::chooses_twice`; the review's R-l4-2). A draw's garrison hero
chooses as it leaves, too. The quest log's button and the resource bar come with that visit's end as with any (a surrender's gold); after a draw the second hero's own
leaving chooses before its sound (`hero_leave_game` 0x4D9FD9), so its dissolve runs in the view already moved, where it rarely shows
(`after-draw` 1830 to 2350; MCL-Q525 (a), as the original's). The visit's end lights sleep's button by the hero gone (0x4AAB3F), a
town chosen or not: the original's slip, drawn for the recordings alone (`Buttons::sleep`; MCL-Q524 (b), MCL-QUIRK-116).

`Aftermath` walks these stages (`Stage::{Levels, Defender, Wait, Raised, Outcome}`), one `After::Battle` of the loop: the same for
a battle shown and hidden, begun by a walk or an answer, in play and from a record, and for the attacker's view of a hot seat.
A defended battle's return (`timeline/defend.rs`) uses its outcome alone: each lost hero in turn, then the flags.

### 9.41 Every battle told, and the visit that goes on

- **Told:** a battle no question began is its visit's `Told::Fight` whatever the object (a guarded pile, a scroll, a garrison beside a
  monster's, a hero's, a town's, an event's); no plain cut is left in a visit. `MCL-STUB-22` ends here (`-21` and `-12`'s garrison
  ended with M7's review, §7.106).
- **The engine tells where a visit goes on** (protocol v173, `cross-lane`; GAM-DEC-007): `GameEvent::VisitResumed { player, hero, rest }`,
  to the hero's owner alone, first of what follows: `Object` (the entered object after its guard, or an Altar's return), `Won` (what the
  won battle leaves), `Event` (the event on the tile), `Jump` (after the battle on a teleporter's exit). Nothing is guessed from
  the events' order any more (`rest_at` keeps the old reading for records before v173).
- **A visit of its own:** the batch is cut there (`engine/resume.rs`), and after a guard (a battle, an offer opened or refused) what follows
  is a second visit keyed `follow(walk)`, past every walk's key, so no walk's end tells it: the end of the one before it does
  (`Loop::go_on`). So a mine, a dwelling, a monolith or a second battle in a monster's zone is told as on any other day, a join and a
  flight let go included, and two battles of one walk are two finds. An Altar's return has met no guard: the same visit.
- **The Whirlpool** whose exit a hero stands on shows ADVEVENT 168's box, then the battle (`MCL-STUB-155`): a fight has a first box.

### 9.42 The boxes (`finds/spoils.rs`)

| What | Text | Picture | Sound |
|---|---|---|---|
| creatures raised | GENRLTXT 147, 146 | creatures (21) | `pickup%02d`, ended at the close |
| a guarded artifact's or scroll's prize | ADVEVENT 8 | artifact (8), a scroll's spell (9) | none of its own; the removal's |
| an event with guards, before them | the map's text, else ADVEVENT 16 | none | none |
| its rewards after them | the game's own of each kind (ADVEVENT 181, 183 ...), as an event without a text | as an unguarded event's | none |
| a monster's treasure, beaten or joined: its artifact | none; ADVEVENT 2 with a full backpack | artifact (8) | none |
| its resources, each | none | the resource | none |

A resource of a treasure is given as its own box closes: the bar follows. With no slot free for a group
that joins, the army dialog comes first (0x4A7116), then the treasure's boxes, though the engine tells both with the acceptance. A
monster pursued after its offer to join was declined leaves what any other does. The group of a monster that joins and what its artifact raises
show as its removal begins (recorded, `after-join` at 1860), a beaten one's artifact once it is gone (`after-order` at 3880). The engine tells a treasure's artifact with no room for it
(`NothingGained { why: Full }`, to its owner; it told nothing before). A guarded pile's take is its plain visit's (kind 6).

### 9.43 A hidden battle (Quick Combat; `CLT-STUB-22`, `MCL-STUB-125`)

`Hidden` carries what a shown battle's screen shows: `asks` (the retreat's, and since L4 the combination's question before the result
window), `result`, and `after` (Eagle Eye's box, the captured artifacts'), laid out by `hidden.rs` from the battle's own
telling (`h3_battle_client::results`), with the map's pictures. The result window stands under the boxes after it, its clip still
(`Draw::under`; recorded, `after-hidden`, `after-hidden-whole`). The mouse is the busy cursor through the questions, the
battle's pointer over the result, a box's own after it; the palettes step every 110 ms meanwhile (as recorded, the writer not read). The
hero is shown with the army, the spell points and the skills of the captured artifacts at the map's return (`Wake::gain`: a record's by
the tables, play's the engine's facts). A sequence played from its record lays them too, the experience by the record's packs. The answer to the combination goes to `Gains::spoil`; a yes is
played once no decision is open, as a gain's.

### 9.44 Play's questions after a battle (`window/after.rs`)

At a walk's reply, an answer's, a level-up's and a battle's return the window asks the session for its open decision once: it is the
visit's next question (`next_question`, `Answer::then`), or the question of the visit that goes on (`gone_on`), whose find is given with
the battle's result. `MCL-STUB-20`'s army dialog is one. What none of them asks M7's review opens over the map (`window/opened.rs`,
§7.106): no choice is made for a player. Two things the games
found: under Quick Combat the battle is over as the walk's reply comes, so a decision open then is the battle's return's, not the walk's
question (`visits::fought_at_once`); and a reward's level-up, or one of the visit that goes on, counts as asked (`after::asks_on`), or its
dialog came twice. **Another human's level** (`held_levels`): from the events told its seat since the last
command, so a level with one offer or none, which the engine takes at once, has its dialog too (`MCL-STUB-26`).

## L5 — What the engine must tell: texts and lists (§9.50 to §9.59)

### 9.50 What the engine tells now, and to whom (protocol v171)

Each fact below is the original's own, read from its records; the rules carry the readings and the sources. Told means: to
the player the original's screen tells it to, by an event, by the view or by an answer to its question. No new fact is in a
view where the original keeps it from the player (`docs/06-security.md` names each).

| Fact | Rule | Told by | The client's use |
|---|---|---|---|
| An ally's quests at the visit | TWN-VEW-009, ADV-QST-011 | `GameQuery::TownScreen`'s `AllySeen::Held::quests` | L9's (`MCL-STUB-220`) |
| A gift's refusal: visited, or the Library's level | ADV-TCH-001 | `NothingGained`, `NothingWhy::Refused` new | §9.51 |
| What a visit teaches its own player | ADV-VIS-006 | `ObjectKnown` to the visitor's owner, `HeroMarked` (`SRV-STUB-4` lifted) | the map's hint, without a new view |
| What a flag shows its new owner's team | ADV-OWN-003 | `ObjectOwned` just after `ObjectFlagged` (`SRV-STUB-10` lifted) | §9.53, and a mine's hint |
| A normal week's and month's name | GAM-CAL-005 | `WeekStarted`, `MonthStarted`, the view | §9.52 |
| The monsters that ask gold: creature and count | ADV-MON-008 | `OfferKind::JoinForGold::asking` | §9.53 |
| The entrances an army defends | TWN-VEW-010 | `Moves::defended` with a hero's moves | §9.54 |
| A map's biography of a hero | GAM-HER-008 | `GameQuery::Biography` | §9.55 |
| An artifact lying on the map | ADV-PIK-007 | the view's `Object::artifact` | §9.56 |
| The player's list of towns | TWN-LST-001 (the town lane's) | the view's `town_list` | §9.57 |

- **Told after the command, by its difference.** What a visit teaches its own player and marks on its hero is told once the
  command is done, by comparing the visits' block with its copy from before (`OwnHeroes::tell_taught`, as movement points and
  marks are told since E16): one place for every rule that marks, a battle's end among them. The block is shared and copied on
  write, so a command that marks nothing compares one pointer.
- **A University's skills** are the visitor's alone (`KnownPart::Offered`), never its allies'.

### 9.51 The visited boxes and the Library's refusal (MCL-Q42 (a))

- **Which boxes** (each handler's first test, the hero's bit of the object; an OK's box of style 1 without a picture, before
  any question, price or level): the Arena ADVEVENT 1 (`visit_arena` 0x49E7D0), a School of Magic 72 (0x4A33E0), a School of
  War 159 (0x4A7A40), the Tree of Knowledge 147 (0x4A6710), the Library 67 and, not marked and below the level, 68
  (0x4A3280, the mark first at 0x4A3294). The other gifts (the Stone, the Axis, the Camp, the Tower, the Garden) had their
  visited boxes since E24 M5 T9c1 and lacked only the engine's word.
- **Ours:** `finds::Find::Asked` for the four that ask otherwise (their box alone), `Find::Library`'s `refused`; chosen in
  `engine::visits::shown` by `NothingGained`'s reason, in a recording by the hero's mark (`Find::of`, before the question).

### 9.52 The week's and the month's name (MCL-Q40 (a))

- **The original** draws `random_between(0, 14)` first at every week's start (0x4C87A6) and `random_between(0, 9)` for a month
  of neither a creature nor the Plague (0x4C8FCC), from its one stream; `player_turn_start` 0x4CC7D0 alone reads both, for the
  message each player sees, and the network game sends them with the turn. So the same for every player, and no rule reads it.
- **Ours:** drawn by a generator of its own from the game's seed, the day and which list, so that **no stream of the game
  moves**: a game recorded before v52 plays on as it did, its name apart. The first week and month have none: no message names
  them. A fair computer's world keeps the name.

### 9.53 The monsters' number and a freed mine's resource (MCL-Q63 (a), MCL-Q48 (a))

- **Only the offer for gold names a count** (`monster_join_for_gold` 0x4A7250 formats the stack's number and price; the free
  offer 0x4A7000 and the flight 0x4A6DF0 name the creature alone), so `asking` is that offer's alone: the player learns no
  number the box does not say.
- **A freed abandoned mine's box** takes MINEEVNT's record and the picture by the mine's own resource (its record's +0x1), not
  by its map subclass 7: `ObjectOwned::production` names it, `visits::mined` reads it, the subclass where nothing was told.

### 9.54 The swords and a visited bank's guards (MCL-Q37 (a), the rest)

- **The cursor** (0x40EA1F on): over the entrance of a garrison (33) or a town (98) not of the player's team the attack when
  an army defends it: a garrison's own (0x40EAD7), a town's by `town_defended` 0x5BDFE0 (a visitor, else its garrison hero's
  army, else its own). A neutral one too (0x40EB1B). Else the tile's kind as any other entrance's, a monster's guard included.
- **Ours:** `Moves::defended` names those entrances where the player explored them, for the hero whose moves it asks:
  `reach::Reach::defended`, one kind with a guarded tile (`Hover::cursor_in`). It is no view field: the garrison's view at
  level 0 says nothing, and a fair computer's world must show its player the same view as the game does.
- **A visited bank's guards** in its hint were on the wire (`Object::guards` once the team visited it, ADV-BNK-006): the
  client's `[hover]` table takes them now, the creature and the first count of its word.

### 9.55 A map author's biography (`MCL-STUB-102` lifted)

- **The original:** §6.9's portrait box, first case: the hero's flag +0x3D9 set shows the text at +0x3DE, an empty one an empty
  box. A map writes it for a hero type (SoD's custom heroes) or in a placed hero's or prisoner's body, the body's winning.
- **Ours:** asked as the hero screen opens and as another hero is listed (`Session::biography`, without waiting; a server's
  answer comes a pass later), kept by the open screen (`hero::Screen::map_biography`), the box's text before every other.

### 9.56 A random artifact drawn as what it became (`MCL-STUB-1` lifted)

- §2.7's picture: the copy's DEF `ava%04d` of its number, class 5; the client draws the game's own template of it (MCL-Q3 (a)),
  the comparisons the original's. `Object::artifact` names it for every artifact on the map, seen or not taken yet; its hint
  is the artifact's name, as a placed one's.
- A fair computer's world knows a lying artifact too (E31's row 32 amended): the player sees the picture.

### 9.57 The list of towns (`MCL-STUB-216` lifted; MCL-Q38 (a))

- **The original** appends a town taken to its new owner's list (`town_change_owner` 0x4C61E0) and closes the old owner's over
  it (`town_remove_from_owner` 0x5BE2D0); a new game's list is by the entrances' tiles.
- **Ours:** the town lane built it at the same time (`master` #1846, 2026-12-28: `AdventureState::town_list`, TWN-LST-001, the
  adventure state hash v37, protocol v169), so L5's own (each town's place among those taken in `h3_towns`, TWN-CAP-004) went
  at the join with `master` (2026-12-29); its test of a capture in both players' lists, observations and worlds stays. The
  lists of the panels, the town screen and `Tab` follow the view's `town_list`.

### 9.58 The recordings and the game

- **The visited boxes** (`find-arena-visited`, `-school-`, `-war-`, `-tree-visited`): the hero's mark written by the situation
  (`visits`; a Tree's needs `hero = true`, its mark being the hero's own field), a step up onto the entrance, the box, Enter. The
  viewer takes a Tree's mark from its content's row, every other's from the visits'.
- **The biography** (`box-biography-map`, `-empty`): a map's text and an empty one, by SoD's customised hero types, which the
  map writer now writes (`Extras::biographies`: nothing else of the type customised).
- **The engine's draws written on the original's map:** a week's name (`rolls.week_name`) and an abandoned mine's resource
  (a `visits` entry's `resource`, the record's +0x1) are forced to what the engine drew under the sequence's `engine_seed`, so
  `game-week`'s and `battle-mine`'s boxes are the same picture in both (E24-design.md §5.13's 361 pixels and §5.21's gone).
- **`facts.window.txt`:** one map with every fact play can show without a stronger hero (§9.51 to §9.57); an undefended neutral
  town cannot be written: the game gives one without a garrison a drawn one, so the town is taken by a battle.

## L6 — A computer's turn as the original shows it (§9.60 to §9.69)

### 9.60 What a computer's turn draws (read 2026-12-29)

`ai_hero_turn` 0x5261F0 again for its calls that draw, `hero_move_step` 0x4805E0 from its sight test to its end (0x4806BA to
0x481264), `status_other_turn_step` 0x4536F0 whole, the five planning sites that step it, `monster_fight` 0x4A6C60 whole,
`sim_apply_losses` 0x424880 to its call of `battle_aftermath`, `adventure_battle` 0x4AD470's branch without a human
(0x4AD54E to 0x4AD690). With `ai_player_turn`, `ai_hero_walk`, `ai_hero_step` (§5.2 of `E24-design.md`) that is the whole
turn; its town visit, its middle (0x428DD0) and its hires draw nothing but an ally's question for resources
(0x4290CC: `MCL-STUB-152`, L5's).

- **A hero's turn:** with points left (0x5262B0), `view_shown` is whether the viewer sees his tile or a neighbour; never under
  Blackout Computer (0x5262B6), **never in a network game** (0x5262C4). A hero not the selected one is selected
  (`hero_select` 1, 0, 1), the view on him where shown. One already selected (he walked last) moves no view. So the view goes to
  every hero with points whose turn comes in sight, also one that then stands still.
- **One panel for all the computers' turns** (0x415F3E; design-m7 §7.107): the next computer's builds none while one shows; the
  panel's next step gives it the new crest and an empty glass, its sand going on. A server's game builds it anew each turn.
- **The hourglass:** its value is 1 000 and the heroes' maximum movement (`hero_max_movement`) as the turn starts; what is
  left the points of the heroes in the player's list (on the map, none in a garrison), at most the value; its target
  (value - left) x 9 / value. Each step of the panel, at most one in 50 ms, raises it by one frame while below, never down.
  It is stepped at a hero's turn and **all through the planning** (0x42E301, 0x42EAB6, 0x42EF6F, 0x42F649, 0x42F86D: in the search, a
  candidate at a time), so the frame trails the target by the time the machine takes to think. A hero the turn is done with has 0
  points (CPU-WLK-011). Nothing else steps it (`status_panel_update` 0x402B90's callers: the planning, the date's window built
  again, an open message box), and the planning runs where the computers are played: on another machine of a network game the
  glass stands.
- **A visit from beside** goes through `hero_move_step` too: `view_shown` by both tiles (0x4806EA, 0x48070D), the hero lifted
  and centred if he was not (`mobilize_hero` 0, 0, 1), **turned** (0x480946), then what stands there. So the view is on
  the visitor, and where it shows the visit draws as the viewer's own: a pile's dissolve and sound.
- **An attack** is the same: the view is on the **attacker**; nothing selects or centres what he attacks. (In a network game
  `network_battle` 0x4ACEF4 does, on the attacked player's machine: design-m8 §8.57, which stands.) An attacker beside
  a hero of the viewer's is always in sight.
- **A battle no human fights** (0x4AD5EE) is reckoned at once. Then, where the view shows: a hero who lost leaves by
  `battle_aftermath` with 0: the view drawn, `killfade.82M`, the middle 224 x 224 dissolved in eight steps of 65 ms, whoever
  he fought (`sim_apply_losses` 0x4248C5); a **monster beaten** the same way (`monster_fight` 0x4A6D2B, no test of a human).

### 9.61 What is told, and to whom (ADR-0016 point 6 as amended 2026-12-29)

- **A step** (`HeroStepped`): both its tiles to every viewer that sees the hero on either, and which it does not see. The view
  folded (and the observation) holds the hero only where it sees his tile. A jump as before: each end to who sees it. To
  every viewer, a server's too: the original draws the step on every machine that plays it.
- **The hourglass's level and the hero whose turn it is** are told by nobody: they are facts of the host inside the client
  (`h3-map-client`'s `host/table.rs`: a single game, a hot seat), handed to the view beside the record (`engine::Live`) by the
  number of the viewer's message they go with. The original's other machines show neither (§9.60), so a server has nothing to
  send: no wire, no protocol version for them. The level is reckoned by `h3_game::computer::Hourglass` from the policy's points, after
  each step too; a hero is given only where the viewer's own view holds him. A step's level goes with its tile only where the
  viewer's own message tells that tile; after a last step it does not tell, the level comes with the next message, without a tile. A record written to a file has neither: its glass
  rises a frame a step as before, and no hero that stands still is shown (a listed difference).
- **A hero who goes into a garrison** is told, to a viewer that does not see it, as one who leaves the map (`HeroRemoved`), as a lost
  one is. The host tells its own view which commands move heroes at a town (`HostTurn::garrison`): that one is hidden at once
  (0x4B9FC0 to `hero_hide` 0x4D76E0: no picture, no sound), a lost one dissolves. One of a player out of the game is hidden too
  (`hero_leave_game`). A server's view shows either at once (its turns are taken at once), its walks shown again dissolve none.
- **No level told yet:** the glass stands empty while the computer thinks before its first command (no point is used), the sand runs.
- **Who took an object from beside, and who attacks without a step,** follow from the hero whose turn it is; in a record without
  that, from a turn told in the same command (`HeroTurned`, ADV-MOV-017).

### 9.62 What the view shows

- A step out of the fog or into it is a step like any other: the hero drawn on his way, the view on his new tile, under the fog too
  (MCL-Q31). He then stands where he went, under the shroud, until a step brings him back; once a tile there or beside it is
  explored he is off the map, unless what is explored shows him (what he did since was told to nobody). Seen again he is added
  as he is then, in his player's colours, and his next walk is that hero's, whether the view's start showed him or not
  (`OtherWalk::came` for each hero come into sight since, by his type: the timeline's one standing).
- A hero chosen: the panel's step, the view on him, drawn. The original shows it for as long as its machine thinks, a time of no
  number; ours holds the draw as a step's at speed 4 (one frame of the window, 20 ms), so that a hero standing still is seen.
- A pickup from beside, a monster beaten, a hero lost: turned, dissolved, with their sounds; in a server's view as before (T11,
  the user's design: at once while waiting, no dissolve in the walks shown again, as the original's records).
- An attack in a game on one machine: the view stays on the attacker, also one who attacks from beside without a step.
- A hero who comes out of the fog in a boat he boarded unseen is in it from that step's first frame (`Sea::Seen`).
- The first day's boxes of the map's events where computers play before the game's first human (strict colour order,
  `MCL-QUIRK-126`): the engine fires them as his turn starts, as on any later day, but the original's game begins there
  (`opt-blue`): they open over his start redrawn (`engine::Played::first_day`, `Before::opening`), not over the last computer's
  window as a later day's do (design-m7 §7.48). In a hot seat too, whose first human is covered before the computers' turns.
- A hot seat's first cover closed while the computers still play: their turns are none he missed (§5.50's replay), so they show as
  any other of a computer's here: the shield, the busy cursor, the hourglass, each step; nothing takes the input.
- Replay Opponent Turn counts what the turns told of the map: not the hourglass's level nor a hero who stood still.
- A computer's turn in which the viewer saw no step ends without a step of the objects' animation (recorded, `game-ai-boat`'s day 3;
  out of sight by `view_shown`, 0x417776; what clears it on day 3 was not read).

## L7 — A click or a key stops a walk (§9.70 to §9.79)

### 9.70 What the original does, and the timeline's walk (`MCL-STUB-24` lifted)

`hero_move_loop` 0x407B80, one pass a tile (read whole for this task from 0x407E60 to 0x4081CE; the recordings `walk-queue`,
`walk-stop-key`, `-press` and `-space` are its windows, exact since M3):

| After a step (`hero_move_step` 0x4805E0, its frames waited out, the hero's slot drawn 0x407EEF) | What the loop does |
|---|---|
| it returned an object, a refusal, a guard's or an event's code (0x407EF9 to 0x407F1C) | the walk ends; the input ring stays **unread**: a click or a key pressed in that step is the map's (or the box's) next |
| a flyer or a water-walker stands where `hero_flight_tile_test` 0x4E5CE0 refuses (0x407F22 to 0x407F7E) | the ring stays unread, the walk goes on to the next node; a message waits until a tile he may stand on |
| else | the ring is read up to its first message of kind 1 (a key down), 8 (left button down), 0x20 (right button down) or 0x200 (0x407FA7); those before it are dropped, **it is taken** and ends the walk (`hero_walk_end` 0x408002); those behind it (its own release among them) stay |

So any key and either button stops it, and does nothing else (in the window a key without a command of the map's too, and Escape,
which else leaves play: `Action::Down`, the review's R-l7-1; Alt is a system key, which the original queues no message for): no box of the right button's, no click on the map, no
hotkey's screen. Then the path is made again from where the hero stands to the same destination (`make_hero_path` 0x4080C9), so
that a click on the destination or M goes on; with Show Route off (0x698774) path and destination are cleared instead
(0x408040 to 0x4080AE). The cursor is set by the mouse (0x40812F), hidden during the walk, shown after it (0x40813C); the terrain's
music goes on (0x408153); a stop has no sound of its own, the step's end's sounds are the last tile's. No clock is read in the
loop: a turn's time that runs out in a walk ends the turn after it. **The path's last node visited from beside** (a pile, a
monster) is a `hero_move_step` of its own, so the ring is read before it: a stop beside the pile leaves it lying.

`h3_map_view::timeline` has done this for recordings since M3; for the engine's walks it kept the message, as the engine had taken
the whole walk before the first frame. Now a walk may be **streamed** (`Move::stream`, `timeline::Streamed`; `timeline/streamed.rs`):
its host tells one step after the other. At a step's end `Loop::goes` says how it goes on:

| The host | The walk |
|---|---|
| told the next step | takes it, whatever waits: the game took it |
| told no more, the walk open | asks (`Loop::step_asked`: the next step, or the stop where a message waits) and stands until it is answered (`Loop::tell_walk`) |
| told its end | ends: by its owner's stop (`Streamed::halted`, the message taken, the path made again), or as the walk's last step ends one: the messages wait where it returned something to visit |

A step told late begins when it came (`Streamed::came`), kept in the walk so that the view's headless check runs the same. At Walk
Speed 4, whose step is one draw with no wait, a streamed step takes `DRAW_MS` (20 ms, what the window holds each draw of one
millisecond) so that a message can come between two.

### 9.71 The engine and the session (`cross-lane`; protocol v171)

- **The visit from beside is a step of its own** (ADV-MOV-013, GAM-DEC-014): `Walk` along a path whose last tile is visited from
  beside stays open once the hero stands beside it; the next `Step` makes the visit, a `Stop` leaves it. So is **the step the points left
  do not pay** (MCL-Q189 (a), design-m8 §8.62; `WalkPlan::ends_by_a_step`): the original tries it in a pass of its own, so a key before
  it leaves the hero his points. `FlyTo` (a whole walk with its stop, a computer's) is unchanged. The whole of a walk stepped to
  its end leaves what `MoveHero` leaves, bit for bit (tests in `h3-game`, `h3-map` and `h3-protocol`): no state hash moved.
- **`Walk` names its pace** (`step_ms`, the walker's Walk Speed: 200, 150, 100 or 20 ms; 10 to 1000 taken, none 150). One command
  for a walk rather than one credit a step: the client sends a server at most ten messages a second, and a step waiting for its
  credit would wait the way there and back each time.
- **`session::game::walking::Walks`** keeps each open walk's next step on the session's clock: `GameSession::deadline` wakes the host
  then, `due` gives the system's `Step` after every other thing due at that moment. Each step is a journaled command of the
  system's, told as any: its owner the step with its points and its reveal, another player what it sees of it at that moment, and
  one who sees nothing of it **nothing, not even an empty message** (that a hero walks somewhere is not his to know).
- **What ends it:** its last step; the owner's `Stop`, at once, the hero where he stands; a hand-over or a resignation, by that stop.
  The server's clock runs on through it (ADR-0017 point 13); when **the turn's time runs out in a walk** the hero is walked to its
  end by the system's steps at once, then the turn ends, as the original's (the review's R-l7-4). A stop that comes after the end is
  refused (`NoDecision`) and changes nothing, as is one from another seat. A lost connection stops nothing: the walk is its
  player's order and is walked out; with nobody in the game its clock stands and so does the walk. A restore goes on from the
  journal's last step with the default pace.
- **The replay and the record:** `<p> walk <hero> <path>`, `system for <p> step`, `<p> answer stop` (format 36's words): a journal of
  such a game re-runs to the same state; the pace is no part of it.

### 9.72 The view reads a walk in progress

`h3_map_view::engine::steps`: `Stream` lays one `Walk` with its `Step`s (and `Stop`) into one `Move`, for the whole record
(`engine::played`) and for the live view step by step (`Walker`, kept by the painter between two steps: a step reads its own few
messages, not the record again). Another player's walk is told as single steps to a viewer in whose sight it comes: they go on one
after the other as they did for `MoveHero`'s, each when it is told, so a waiting view (a server's) sees the walk as it happens and
its halt where its owner stopped. Shown again later (the walks missed, a hot seat's cover's) a stopped walk that went on is one
walk: an end that changed nothing (`End::quiet`) halts nothing there.

### 9.73 The hosts and the window's loop

- **On this machine** (`host::table::Table::step_walk`, a hot seat or a single game): the window asks for a step when the one
  before has shown, in the same pass, and gets it. Nothing of the walk is ahead of the screen, so a click ends it after the very
  step it came in, as the original; the host's clock stands meanwhile (§9.70: the turn ends after the walk) and counts the walk's
  time with its next reading. An own command of one tile stays `MoveHero` (nothing to stop).
- **A server** steps on its clock. The window **never waits** for a step: at each pass it looks for what came (`Session::stride`),
  sends `Stop` in the pass that reads the click, not at the step's end, and goes on drawing. The walk's own answer is waited for as
  any command's (design-m8 §8.33); where that took longer than a frame of the walk's (50 ms, `GRACE_MS`) the hero sets out as it comes
  (`strides::answered`, `Streamed::came` of the first step), for each later step is as long on its way and so comes as the one before
  ends. What the way or the server took longer once: a step due and not there is looked for every 2 ms; for 50 ms no frame past the
  step's end is shown, then the step is shown as if it had come in time, its first frame shorter, the walk no longer. After that the
  hero stands between two tiles' steps, everything else of the map moving, and walks on when it comes; the later ones are then in time
  again.
- **A stop that comes late** at the server (the step taken before it came): the step is walked, then the hero stands. No rubber band:
  the view never takes a step back.
- **The cues** (sounds) are taken up to the end of the step whose next is asked, so the next step's come in order.
- **A view opens on a standing hero:** a seat taken again in mid-walk (a new window, another machine) is waited for until the server
  walked it out (`play::view_opens`). A connection lost and taken again under the same window reads on: the steps are among what it
  missed.


### 9.74 What a step costs the window

- **The viewer's own walk:** its record is read whole twice (as the first step is told and at the walk's end), a step between from its
  own messages (`Walker`, §9.72), its reveal's pictures and the walk's rest laid out. Measured in §9.75.
- **Another player's walk** is a reading of the whole record for each step told in sight (`paint::live_turns`, design-m8 §8.20), and the
  map's clock stands meanwhile (design-m8 §8.54). `window::grafts` bounds it: the next reading waits four times as long as the last
  took, so of a long game's record several steps come at once and at most a fifth of the time is spent reading.
- **Where the timeline waits** for a step nothing may change on the map: the window looks half a second ahead, not ten minutes
  (`window::ahead`, L2's for another player's turn).

### 9.75 Measured

A walk of 19 tiles at Walk Speed 2 (150 ms a tile) over a local `h3-server`, and on a wire of 60 ms each way (`slow_wire.py`'s new
`<way>`); a sandbox of two CPUs under other builds' load:

| | From the click to the last step's start (18 steps, 2 700 ms) | A step looked for after it was due, at most |
|---|---|---|
| Before (`MoveHero`, L2's branch), local | 2 700 ms (the whole reply laid out in 5 ms) | — |
| `Walk`, local, `GRACE_MS` 15 | 2 748 ms | 48 ms |
| `Walk`, local, `GRACE_MS` 50 | 2 700 ms (twice) | 127 and 55 ms (the loop's own pass; the step was there) |
| `Walk`, 60 ms each way, begun at the click | 2 832 ms, the hero standing 132 ms after his first tile | 132 ms |
| `Walk`, 60 ms each way, setting out as its answer comes | 2 835 ms, of them 135 before he sets out | 59 ms |

On an XL map of two levels (`War of the Mighty`, 144 × 144) a walk of five tiles through the fog takes its 750 ms; its replies are laid out
in 15 ms (the first) and 48 ms (the end), the steps between in 83 ms at most.
**Late in a game** (the review's R-l7-7): the same walk on that map's day 29 against seven computers (5 552 commands, the seat's
record 416 KB): 24 ms, 37 ms and 32 ms at most, so the readings do not grow with the game so far; the soak measures a player's own.

### 9.76 Played

- **`walk-stop.window.txt`** (hot seat, on `walk-stop.toml`'s map): Red walks to a pile eight tiles off, stopped by the right button's
  press, on by M, the pile taken from beside; eight tiles on, stopped by Space, on by M; Blue sees both walks again at his turn's start.
- **`walk-stop.online.window.sh`** (two windows over a server; `WAY=` the wire's milliseconds): the same of Red's, Blue's window
  waiting and seeing each step as it is told.
- The games played by hand before (`judgement-day.window.txt` and the others) name their replay the script's byte for byte: since L7
  a window's walk of two tiles and more is `walk` with its `step`s, so the commands are more and **the final hash the script's**.
- **Sounds:** none new (§9.70).

### 9.77 Escape in play (0x40943A)

- **Found by the soak** (§9.78): the viewers' own quit key (Escape since M2) still held in play. On the bare map it left play at once,
  unsaved; in a battle it ended the program. The rule "faithful" decides it (the lead, 2026-12-29).
- **Read:** `adventure_key_down` 0x408C40, scan code 1 (its switch's case 0, 0x40943A), on any player's turn: the videos paused, GENRLTXT
  70 (`shell.main-menu.quit`, the main menu's Quit's too) in a `message_box` of style 2 (OK, Cancel), the videos on; OK (0x7805) ends play to
  the main menu (`screen_request` 0x6976D8 = 108, 0x40948C), Cancel goes on. Nothing is saved or offered to be. In a battle
  `battle_buttons`' key switch (0x4758FB: the codes 20, 33, 63 to 66, 72, 80) has no case for it, and no button of either panel has it for a
  hotkey: it stops Auto Combat as any key down (0x4741F9) and does nothing else.
- **Built:** `window/parting.rs`: the question a box of the host's over the map (`Replay::say_box`), its answer read at the next pass; the
  battle's keys in play without the quit command (`Keys::without`, `battles::play_s`). One window loop, so the shell's games (`h3-client`),
  `h3-map-view play` and `connect` have it alike. A record's and a still's viewer keep the key; the window's close button ends the program.
  A walk takes Escape as any key (§9.70).
- **The question is the viewer's own** (the join's review, R-join-5 to -8; `HostBox::own`): what the session keeps while it is open, his
  turn or an attack on him, closes it with its Cancel as any box he opened (MCL-Q104 (b)); so does the end of his turn's time, which
  now tells every host's box closed (`Loop::dismiss_box`: before it Escape did nothing any more in that view). Asked right after a walk
  too: the second in which the viewers' key was still meant for the walk (M8 T11) holds for an unattended view alone.
- **In a server's game** its OK keeps the seat for the grace, as the closed window does. MCL-Q149's option (a), the user's choice, names
  the quit key so, though the original's is a leaving as the options' Main Menu is (design-m8, the leaving's table). That key asked nothing
  then: `MCL-Q548`.
- **Not built with it:** L and N, the same shape with GENRLTXT 69 and 68 (`MCL-STUB-184`, L11's).
- **Sounds:** the box's own.

### 9.78 The soak: a game that plays itself

`h3-map-view soak` (`h3_map_client::soak`; how to run it: `clients/capture/README.md`). Play's own path and nothing beside it: the hot seat's
session, the timeline, the window's loop, the hosted windows and battles, on `Window::headless`, whose clock moves only in its waits.

- **The joins:** the window tells its script what it shows (`Window::tell`: a dialog's name, a battle, the map), and at each pass of the map's
  loop one who looks on (`window::watch`) is given the painter, the replay, the session and the report. Neither changes anything of play.
- **The player** (`soak/player.rs`, `soak/hand.rs`): drawn from the seed; on the map at rest it chooses an act (a walk by two clicks, mostly onto an
  object reached today, at times stopped or past the day; an arrow key; a panel's key or button; a list's slot; Escape; End Turn), in a window
  it presses at random and where a press changed that window before, then closes it. A battle's loading thread is waited for, so a game is
  its seed's, whatever the machine does.
- **The judge** (`soak/truth.rs`): at rest the seat's folded view is the engine's (`observe`); the running map is that view drawn afresh
  (`paint::running`, M8 T9's oracle, no test's alone any more); the panels, the hero list with its points, Next Hero, each own hero's tile and
  facing. Beside it: refusals and failures in play's report, a walk the view offered that did nothing, a pass over 400 ms of the thread's
  own time, a map, box or window that comes to no rest, errors, panics.

## L8 — The adventure options, the dig, the puzzle map (§9.80 to §9.89)

### §9.80 The Adventure Options window (`adventure_options_run` 0x41AB00)

The adventure screen's button 9 (A) keeps whether the selected hero is lifted (the manager's +0x20C), puts it back on
its tile with the view drawn (`adventure_hero_stop` 0x417680 with 0, 1), and runs the dialog 0x4051D0: at (255, 106),
289 × 387 with a shadow, `AdvOpts.pcx` in the viewing player's colours, five 49 × 51 buttons at x 25 (View World y 24,
the puzzle map 82, Dig 140, scenario information 198, Replay Opponent Turn 256), OK at (203, 313), the hint's label at
(6, 360). The keys V, P, D, I, R; Enter and Escape OK. **Disabled** (state 0x20): Dig without a selected hero; Dig and
Replay on another player's turn (`player_is_human_both`); Replay without another player's turn record
(`turn_records_of_another` 0x49DA70).

Its procedure 0x405730 reads the texts by item less 1 from 0x6A6530: Help.txt's records 370 to 374 and 376, column 0 the
hint, column 1 the right press's help. A disabled item is found by the mouse too: it has both. The item last entered
(0x65F46C) is no field of the dialog: the next window starts with it. Play's starts with none, as MCL-Q230 answered for
the Hill Fort's. **The cursor** stays the adventure cursor's arrow until the mouse enters another item, then the default
cursor's frame 1 over one (the background too) and frame 0 outside (0x40585C, 0x4058D7; recorded).

After the dialog the result's command runs (1 the view of the world with no spell, 2 the puzzle map, 3 the scenario
information, 4 the dig, 5 the replay), then, **where a hero was lifted before**, `mobilize_hero` with 0, 0, 1: the hero
chosen again, the view centred on it, its path made again; nothing where the dig lifted it already, so after a dig the
view stays.

**On the map without the window** (`adventure_key_down` 0x408C40): P, V and I on any player's turn, D on the viewer's own
with a hero selected; none of them lifts the hero afterwards.

**Ours:** the model `h3_map_view::adventure_options`, the loop's part `h3_map_view::timeline::screens` (what the host
closed and answered kept in one field of its facts, `reach::Hosted::screens`, by the millisecond asked), play's host
`options_play`; the joins in `window.rs` one block and one command.

### §9.81 The dig (`hero_dig` 0x40EC90)

Refused in this order, each a box of style 1: the points not the day's maximum GENRLTXT 57; a full backpack (64) 248;
then the hero is lifted without centring (`mobilize_hero` with 0, 0, 0); water 61; a tile not diggable 98. Else
`DIGSOUND.82M`, the Hole put on the tile (nothing drawn before the box), and either `UltimateArtifact.wav`, GENRLTXT 59
with the artifact's name after it, the artifact's own text, the terrain's track asked and the Grail given with its goal
test, or GENRLTXT 60. Last the digging's sample is waited for (`wait_for_sample` with −1), the points are 0, the status
window is built again and, as the hero cannot move, its path made again with the view drawn, both lists drawn and Next
Hero set by the kingdom.

**Ours:** the engine's `Dig` (TWN-DIG-001) decides and refuses; `screens_play::dig` turns its events or its refusal into
the boxes and what the loop shows; the Hole and the points are the record's. The Grail's place is told by nothing but the
engine's `found`.

### §9.82 The puzzle map (`puzzle_map_show` 0x41A7F0)

Shown by the options' button, P, the view of the world's button (§9.83) and an Obelisk's **first** visit by the player's
team (0x4A9872: ADVEVENT 96's box, then the map; a later one ADVEVENT 97's box alone).

- **The window** (0x52C1E0, 800 × 600): `puzzle.pcx` in the viewer's colours, `puzzlogo.pcx` (607, 3), the title GENRLTXT
  464 (BigFont, colour 7) at (607, 73), OK (`iOkay32.def` at (670, 538) in `box66x32.pcx`), the adventure screen's resource
  bar. Its constructor's end stops every sample and fades the music out (`effects_stop_all` 0x599D90 with 1), then
  `Obelisk.wav`.
- **The pieces** (`puz<code><nn>.pcx`, the code by 0x681880) are drawn in their ranks' order (`puzzle_piece_order`
  0x681F64), index 0 transparent, then the view's four corner gems; shown whole.
- **With Obelisks:** the adventure view in the puzzle's mode (TWN-PUZ-002) at the puzzle's origin, the path's cross at the
  Grail's tile, the rectangle (8, 8), 592 × 544 turned grey (`pcx16_adjust_hue_saturation` with a hue of 0.625 and a
  saturation of 0), the pieces still covered, the gems; the first picture dissolves into it in 8 steps of 220 ms where a
  piece is uncovered.
- **At its close** the sample is ended; the whole screen is updated and shown, the terrain's track asked again and the
  surroundings looked for, unless the view of the world is open.

**The cross is never ours in play** (decision 284, the user's: neither the view's place on the map nor the Grail's tile is
told, even after the dig); a recording's comparison alone draws it, and gives the objects the original's phases (play's
are 0).

- **As its loop begins** (`dialog_run_modal` 0x5FF460) the window's items are drawn again: `puzzle.pcx`, open (index 0) where
  the view is, over the gems' rims beside it (recorded: the rims show only while the pieces dissolve).
- **The view's tiles** are the adventure view's: the columns from x = 0, the first and the last 24 pixels of the rectangle's
  wide, not 32 from its left (recorded); the covered tiles' centres of the original's computer (0x52C8B0) lie 8 pixels right
  of theirs.

**What the session tells** (protocol v171, `cross-lane`): the original draws the map under every pixel no covered piece's
picture draws, so a tile at an opening's edge shows in part. The engine told the pictures of those tiles alone whose
centre shows, which would leave holes along every edge. Since L8 each piece's *touched* tiles are harvested beside its
covered ones (`touches`, the pack's `[town.puzzle]`, on the tiles as they are drawn) and the pictures are told of every tile
an uncovered piece touches (`h3_game::puzzle_opened`); one of them off the map has the frame of the map's edge the original
draws there (`PuzzleEdge`). The tiles' codes (`Puzzle::tiles`, the env's too) and every hash stay as they were (MCL-Q557 (a), the user, 2026-12-29).

**The scenery's cells** (`TWN-STUB-26` lifted, the user's wish of 2026-12-08; `cross-lane`): the original places an object on
every tile of its picture and draws a piece in the cells its `.msk` colours or shades (0x505B20), so a mountain whose anchor
lies below the view still shows its peak in it. A map's file holds no `.msk`; `h3_map::pictures` has the 591 scenery
pictures' cells (`pictures/cells.rs`, written and checked by `clients/capture/h3cells.py`), the hosts give them with the
map's pictures (`MapPictures::cells`, never told), and the session tells scenery by them: the puzzle's, the view of the
world's and the regular view's. A picture the table lacks counts by its masks and its anchor, as before.

**Ours:** the model and the drawing `h3_map_view::puzzle` with `scene::puzzled`, play's host `puzzle_play`; while the
pieces dissolve the inputs wait, as in the original's loop. The view is drawn on a small map of its own with a margin of
7 columns and 5 rows before its first tile: what stands at the edge is ordered among the others by its cells beyond the
view too (0x505342). Four factions' pieces leave a few pixels of the view bare (Castle 2, Tower 4, Dungeon 7, Fortress
3): the original shows the grey map in them before any piece beside them is gone, ours is told nothing there.

### §9.83 From the view of the world, and the scenario information

The view of the world's button 19 and P (0x5FCC69): the screen fades out (three steps of 50 ms, the channels shifted down
0, 1 and 2 bits, then black: `screen_fade_out` 0x6030E0), the puzzle map, which fades out in turn, the window's items and
its part drawn again. Its next message asks the terrain's track again (0x5FCB55); the surroundings stay silent until the
map looks for them. Ours: `world_play`'s `Over`, the sounds the map's loop's (`Dialog::puzzled`).

**The scenario information** (0x567290, read whole): the shell's scenario panel moved by (−3, −6) inside a dialog at
(18, 7), 763 × 585, on `AdvOptBk.pcx` and `GSelPop1.pcx`, with a row for each playing colour in place of the list (its
kind, handicap, town, hero, drawn bonus), the difficulty's five buttons disabled, Back. In a campaign's game the campaign's
own screen (0x4590C0) runs instead.

### §9.84 Replay Opponent Turn (`turn_records_replay` 0x49D7A0)

Every turn record since the viewer's last turn is undone, the view drawn and shown, then done again in order, the current
player's own without showing it; Computer Walk Speed above 4 counts as 4 and Blackout Computer as off meanwhile; a key or
a button down shows the rest no more. At the end the hero or town selected before is selected again with the view on it.

**Ours:** M8 T11's `timeline/missed.rs` shows the others' walks again at the start of the viewer's turn from the map as
their turns found it. L8 keeps that map for the whole turn (`missed::Kept`, in a single game's view too) and runs the same
stage from the button, whose end lays the present map and selects again (`Missed::back`). The button is enabled where the
others' turns told the viewer something of the map, its fog too (MCL-Q556).

**After a load** (L8b, the review's R-l8-1): the original's save keeps the turn records (`turn_records_write` 0x49DC60 from
`saved_game_write`, `turn_records_read` 0x49DAC0 from `saved_game_load`, whatever the save's kind), so the button shows them
there too. Ours keeps no second store in the save: the re-run of a loaded game's commands tells its players again from the
last round on (`GameSession::restored_told`: the game as it stood before the last turn's end of the player whose turn runs,
then what each command since told, as it did then), so each seat's record holds the others' last turns; a server's game hosted
again after a restart or from a save does the same into the records its seats fetch (`reopened_told`). The first view of a
loaded game begins where its turn stands (`Seats::loaded`), so its loop has no other's turn: the host sets those of the seat's
record up beside it (`Seats::others`, `others_play::Kept`) and, asked by the button (`Screen::Replay`), shows a loop of them
alone over the map (`reach::Hosted::again`), a key or a button its end. The other humans of a loaded hot seat begin their next
turn with all they missed since their own last one, before the save too.

**Which views ask the host** (L8b's review, R-l8b-2, -5). The original drops at a turn's start the records of that turn's player
alone (0x49D6C0), so its button always shows all since the viewer's last turn. A view of ours keeps what it was told itself, which
is less wherever it began after that turn's end: a loaded game's; a seat's taken again while another plays; a hot seat's human with
a computer's turn before the next human's, whose view waits through the computer's turn and is left as that human's begins. For
each the session gives the turns since the seat's last turn's end, or none where the view began before anything was told after it
(`Seats::others`), and the loop is told before which of its turns they are the host's (`ScreensHost::replays`): the view's later turns
are its own again. A view that waits through another's turn asks as the viewer's own turn joins it (`others_play::before`). The
round reaches a seat in every way it takes its place: joined, taken again, and seated by the setup's Load, whose client fetches the
record its server had filled before it came (`remote::missed`).

**What stands beside the walks** (R-l8b-4, -6). 0x49D7A0 undoes the records and draws the view: the date, the amounts, the lists and
the buttons beside it stay today's. So the host's loop begins from the kingdom, the buttons and the view the map shows
(`Kept::over`), and ends without showing the turn again: the map under it does. The sounds are one stream for both loops: the
second begins by stopping what the first left playing, its step and the four surroundings (`Sound::handed`), and the map's does the
same as it takes them back. In a server's or a hot seat's game it is the turn's start's replay, battles and fades too, as the button's
over a view's own turns (design-m8 §8.69; `reach::Hosted::humans`).

**No wait lies between the click and the replay:** measured in play twice (2026-12-29, each input's time beside the loop's), the walks
begin with the button's release and their first frame shows within 10 ms, then one each 50 ms. The stretch without a frame before it
is the options' window standing open, unchanged, until the click.

### §9.85 The order of an unseen object (MCL-Q558 (a), `MCL-QUIRK-136`)

`place_object_tiles` 0x505B20 puts an entry on every tile of a picture's rectangle, also where the picture is empty, and
`tile_draw_insert` 0x505230 compares a new object at an equal layer with the one it walks past alone. So an object between two
others can decide which of them lies on top, on a tile where it draws nothing itself. A view is told an object by the cells it
draws (L8), so one that reaches a seen tile with empty cells alone is unknown to it, and it orders the two without it. The
real-asset gate (`h3-map-view check-assets`, `orders_by_unseen`) counts where that changes what shows on the shipped maps: see
MCL-Q558 for the count and the choice: the two stay ordered without it (the user, 2026-12-29).

## L8b — The scenario information in play (§9.86 to §9.89)

### §9.86 The window

`scenario_info_run` 0x513740 (the options' button 3, the key I) runs in a campaign's game the campaign's own screen
(0x4590C0), else the dialog of `scenario_info_players_create` 0x567290: (18, 7), 763 × 585, no shadow, `GSelPop1.pcx` at
(393, 0) and `AdvOptBk.pcx` at (0, 0). **Every item stands at its place on the scenario screen less (3, 6)**, so ours is that
screen (E27, `h3_view::shell::scenario`) in a mode, `Scenario::informing`, its corner at (15, 1):

- **Gone:** the list, Show Available Scenarios, Random Map, Show Advanced Options, Begin and the options' two title lines; in
  their place GENRLTXT 662 (bigfont, colour 8, centred, (55, 18, 334, 59)).
- **Disabled:** the difficulty's buttons, the game's selected; the duration's bar.
- **The rows** (0x5693A0), one for each colour in the game that the map lets anyone play, 50 px apart: the flag a picture
  (`adopflg*.pcx`, no button), the bar, the player's name, who may play the colour by the map, the handicap's name in a game of
  several humans alone, the town and the first hero as the game was begun, the bonus as drawn; no arrow.
- **The flags** (0x5698C0) by the viewing player's team.
- **The procedure** (0x5699C0): a right press on a town, a hero or a bonus shows its popup, on the flags the teams' dialog, on
  another item its help; Back (Escape) ends it; nothing else is taken.
- **The boxes' frame:** the popups and the teams' dialog give theirs no colour. Play keeps `dialgbox.def` loaded to its end
  (`play_preload_names` 0x65F4C4) and every message box gives that one copy the viewing player's colours (0x4F6B49), so they come
  in them, as the helps do; before a game they come in the file's blue. Ours: `informing::framed`, always the viewing player's
  (before the first box of a game the original's are blue still: MCL-Q560 (a), `MCL-QUIRK-137`).
- **The marks** (R-l8b-1): the victory's and the loss's pictures by the conditions the game plays by, as their words. The build
  drops a goal or a loss that cannot count (GAM-VIC-002), and the original's start writes the standard one over the map's
  (`victory_standard_set` 0x4BF780) before the window reads it for both.
- **The name:** the map's own string, also an empty one; "Unnamed" is the scenario list's word (R-l8b-8).

Lent to play as Save's screen is (`Dialogs::information`, `in_play::informing`), on another player's turn too; a host without
the shell's dialogs (the map client's own window) keeps the notice.

### §9.87 What it tells

- **The conditions in the game's own words** (`h3_map_view::scenario_information`): the victory's (0x5139E0, GENRLTXT 229 to
  235, 319 to 326 and 669), 234 after a special one where the standard one counts too; the loss's (0x513800, 225 to 228), a
  day limit as month, week and day. A town is a castle (318) while it has a Fort, a Citadel or a Castle, else a town (49); a
  monster by its creature and the part of the map it stands in, by thirds of the map's side: the west and the east column's
  three parts, and **the middle for the whole middle column**, as the original's comparisons at 0x513CF8 to 0x513E0B have it
  (not north nor south; the rumour's own test is another, GAM-RUM-004).
- **The facts** are the view's (names, handicaps, bonuses, conditions, the heroes' looks) and one answer of the game's,
  `GameQuery::Scenario` (protocol v173, GAM-SCN-001): the map's header, the difficulty, each player's faction and first hero as
  begun, the towns, the heroes and the monster the conditions name. The original shows all of it to every player, a Random choice of
  another as it was drawn; an observation still keeps another's faction to itself (MCL-Q559 (a), the user, 2026-12-29).
- **A hero a condition names** goes by its own record's name (0x5139E0, 0x513800), met or not: the answer has its id
  (`victory_hero`, `loss_hero`), its look is every player's (GAM-HER-006). The view's goal has the type alone.
- **The duration's** record from the turn's limit; a server's limit that is none of the eleven shows as unlimited.

## L9 — The quest log (§9.90 to §9.99)

### 9.90 The window (read 2026-12-28)

Read whole: `quest_log_open` 0x52E430, its dialog `quest_log_create` 0x52D8C0, the rows
`quest_log_item_text` 0x52E270, the bar's callback `quest_log_scrolled` 0x52E170, the procedure
`quest_log_proc` 0x52E410, the vtable `quest_log_vtable` 0x640648; its three callers
(`adventure_command`'s id 5 at 0x409AC8, `hero_screen_proc`'s item 128 at 0x4DD5BB,
`swap_button_click`'s 85 and 86 at 0x5B1140 to 0x5B1170).

- **The window:** (205, 32), 389 × 535, whoever opens it; the flags 2 (**no shadow**), the arrow cursor
  set. Items in the executable's order: 0 `QuestLog.pcx` whole in its own colours (the title is in the
  picture; its torn edge is index 0, clear: what lies under shows there); **1 to 16 the rows**,
  `smalfont.fnt` colour 1 centred at (45, 122 + 20 k), 285 × 20; 17 the bar (335, 112), 16 × 343, not
  blue (`OvButn2.def`), its page 16, no keys; 0x7802 the OK `QLexit.def` (324, 470), 32 × 32, **Enter its
  only key**.
- **There is nothing else:** no picture of a quest, no hint and no status line, no right press's text, no
  click on a row, no deadline, no reward. Its procedure is the base's (`dialog_proc_base`: the turn's
  time and a kept network message close it) and the message box's (the OK).
- **The list** (at the opening alone): the Seer's Huts, then the Quest Guards, each in the map's order,
  whose record holds a quest, whose bit of the colour is set and whose type has a log text. An expired
  quest stays; one completed by anyone is gone. The bar's ticks are the count less 15, so it moves from
  seventeen quests on. A row past the list's end is not written (it was empty and stays so).
- **Whose:** the adventure screen's the viewing player's; the hero screen's the **hero's owner's**; the
  meeting's only for the viewing player's own hero, the **current player's** (the same but in a network
  trade: MCL-Q565).
- **The button** (`quest_log_state` 0x4039B0, §4.1 of E24) is lit by the same tests; the hero screen's
  and the meeting's are always lit, so they open an empty log too.
- **Sounds:** `button.wav` as the OK goes down (`button_press` 0x4568B8, the ledger's row set); the bar
  and the opening none (`scripts/exe.py sounds`: no site from 0x52D8C0 to 0x52E6B0).

### 9.91 A row's text

SeerHut.txt's record **5 × type + 1** ("log") in the column of the seer's or the guard's variant
(`seer_hut_log_text` 0x574070, `quest_guard_log_text` 0x572D60), with the quest's **list** (its vtable
+0x18) and a hut's seer's name. The list by type: 1 the level, 2 the primary skills above 0, 3 and 8 the
hero's name (its record's, so the map's own), 4 the creature's plural, 5 the artifacts, 6 the
counted creatures, 7 the resources above 0, joined as in the hint (§4.12 of E24); **9 an empty text**
(0x572650), and its log record (46) is empty too: a quest to belong to a player is in no log and lights
no button. The custom texts of a map never show here. The three variants' log texts are the same in the
English files; the form is chosen by the variant all the same.

Built: the keys `map.quest-log.1` to `.9` (`clients/text/keys.toml`), `h3_map_view::quest_log` (`text`,
`rows` of the engine's log, `lists` the button's state), `hover::contents::quest_list` split out of the
hint's text.

### 9.92 What the engine tells (protocol v171, `cross-lane`)

The view's `quests` (ADV-QST-011) had every fact but three, each now told with the entry
(`QuestLogEntry`):

- **`variant` and `seer`** (ADV-QST-014, MCL-Q564): the original draws both as it reads the map
  (`quest_init` 0x56CB80, `seer_hut_load` 0x574A1D: the r-th of the 48 names no hut before it has) and
  keeps them for the game. The engine draws them as the setup stream's last draws
  (`AdventureState::draw_quest_words`), keeps them in the static map and hashes them after the quests'
  block, on a map with quest objects alone: no other draw, hash or version moves.
- **`hero`**: the id of the hero a mission names, only where the map gives it a look of its own
  (`h3_game::HeroLooks::named`, kept with
  the words), so that its own name shows (`GameObservation::hero_looks`).

An ally's quests (MCL-Q331 (b)) are L5's: `AllySeen::Held::quests`, laid into the screen's view by
`town::played::lay_in`.

### 9.93 In play

- **`h3_ui::quest_log`** (common): the layout's `[quest_log]`, `layout`, `Open` (`press`, `moved`,
  `release`, `key`, `key_up`, `sounds`, `draws`). **Over the map** `crate::quest_play` hosts it: the button
  and its key ask it of the host (`Loop::quests_asked`, `Hosted::quests`), on another player's turn too;
  it sends nothing, so a server's seat needs no more than its view. The button is lit at a view's start
  by the engine's log (`engine/panels.rs`) and set again at every visit's end (`visit_and_update`
  0x4AAAA0's `quest_log_state`): `Hosted::log_lit`, told from the session's view after each reply as
  L1's treasury is (`crate::purse`, §9.10). **Over the hero screen and the
  meeting** it is their child (`hero::Child::Quests`), every input its own until its OK.
- **`MCL-STUB-103`** and **`MCL-STUB-220`** lifted, `MCL-STUB-7`'s notice of the quest log gone from
  play (`Notice::Quests` is left to a loop whose host takes no quest log).

### 9.94 The recordings

`clients/map/quest-log/set.toml`: **32 recordings, each exact twice** (`h3map.py quest-log`, 2026-12-29),
six situations: twelve quests of the types 1 to 8, the huts' before the guards' (`few`, by the button and by
Q, from the hero screen); every deadline passed (`few-expired`: the same picture); forty and seventeen
quests under the bar (its arrows, its track, its thumb dragged, let go, let run off); rows wider than
their 285 pixels (`long`: cut at the row's end, the rest wrapped out of its height); no quest (`none`);
two huts from the meeting (`meeting`); the OK held and left, closed by a click and by Enter onto the map,
the hero screen and the meeting; a row clicked, the right button on a row and on the OK, Escape and Q:
nothing. The type 9 quests of `few` are in no row, as read.

The original draws its own variants and seers' names, so the harness writes the engine's into its game
(`h3quests.py`, `write_words`), and the visited bits of all but the first object (its `visits`); the
first is visited by a step in the game, whose end lights the button. Compared inside the window's box, but
where its picture is clear (9 627 pixels of the torn edge): what lies under shows there in both.

**Not recorded:** an ally's garrison hero's (its log is the same window; the owner's quests are the
engine's test); a turn's time running out over it (the base procedure's, as every dialog's); a network
trade's meeting (MCL-Q565).

### 9.96 A quest object's visit (read 2026-12-29)

`seer_hut_visit` 0x573670 (`visit_object`'s case 83) and `quest_guard_visit` 0x572B60 (case 215):

1. No quest (a hut's cleared by its completion), or the deadline passed: a hut sets the colour's bit and shows SeerHut.txt's
   record 1 in the column `crt_rand % 3` with its seer's name; a guard without a quest does nothing, an expired one shows
   record 1 in its variant's guard's column and sets no bit.
2. The colour's first visit: the proposal (vtable +0x14); a later one that fails the check: the progress text (+0x10).
   Then the bit is set.
3. The check passes: a yes/no box (style 2) of the completion text, a hut's with its reward's picture. Yes: the take
   (+0xC), then the hut's reward (`seer_reward_give` 0x573C80) with **no box** and the quest cleared, or the guard off the
   map (`artifact_pickup_remove` 0x49E170: a pickup's sound, its dissolve). No: nothing.

- **A default text** is SeerHut.txt's record 5t - 3 (proposal), 5t - 2 (progress) or 5t - 1 (completion) of the type t (1 to
  9), in the columns 1 to 3 (a seer's variants) or 4 to 6 (a guard's), with the quest's list (§9.91), a level or a colour in
  lower case; a monster's with the third of the map it stands in (`direction_names` 0x6A5C48: ARRAYTXT 148 to 156; x < w/3,
  up to 2w/3, past it) and " underground" (0x683228) below. A hero or a monster the map does not name builds none.
- **The progress text** names what the hero lacks alone, in full amounts, of skills, artifacts, creatures and resources, and
  shows those pictures alone; the map's own text stands whole. The engine tells which entries (`QuestText::Progress`).
- **The days left** ("deadline less today", record 47 after a space) follow every proposal but resources' (0x571B42) and the
  progress texts of a level, a hero, a monster, "be a hero" and "be a colour's"; not those of artifacts, creatures and
  resources (0x56FADA, 0x570ABF, 0x571A2E); the skills' own text with a deadline, their **default without any test**
  (0x56DC82): without a deadline to the day -1 (recorded; play says it with a deadline alone, MCL-Q566 (b),
  `MCL-QUIRK-141`; the comparison the original's).
- **Pictures** (`message_box_picture` 0x4F4EB0's types): a level 17; skills 31 to 34 with the value and bit 16 (value and
  name, no "+"); a monster 21 without a count; artifacts 8, creatures 21, resources their own, eight to a box, the text on the
  first alone (`message_box_pictures` 0x4F7690, its 0x4F782E); none for a hero or a colour. The question's by the reward's kind
  (`seer_reward_picture_value` 0x573F10): experience 17 (with Learning), spell points 35, morale 14, luck 11, a resource,
  a primary skill 31 to 34, a secondary 20, an artifact 8, a spell 9, creatures 21.
- **The borders** (`visit_object`): a Border Guard without the key ADVEVENT 18, with it 17's question (§5.4); a Border Gate (212)
  without the key 18; a Keymaster's Tent 19 the first time, then 20. Boxes of their text alone.

**Built.** `h3_map_view::quest_visit` (pure): the texts, the pictures, the reward's picture, by `Asked` (the log's quest and what
the texts name). The engine tells the rest (v173): a visited hut's seer (`Known::Seer`), the map's own texts
(`QuestShown::text`, `OfferKind::Quest::text`), the missing entries, the experience with Learning, an expired guard's variant.
The empty message's variant is the original's own draw: the view takes the three in turn (as a pickup's sound).

### 9.97 The recordings

A situation's quest takes a `deadline`, three `texts` and a `reward`; with `quest_checks` the harness writes what the selected hero
meets of each quest (`[hover]`'s `quest_checks`, `Mem.quest_checks`: the check read type by type), the map file gives the
rest (`paint::errands`). Kept texts are named by their record (`h3lod.quest_label`).

**35 recordings, each exact twice, ours 0 pixels from them** (`clients/map/sequences.toml`, `quest-*` and `border-*`):

- each of the nine types at the first visit and at a later one that does not meet it (`quest-level` with its sounds, `-skills`,
  `-hero`, `-monster`, `-artifacts`, `-creatures`, `-resources`, `-be-hero`, `-player`), nine artifacts in two boxes
  (`-nine`), a deadline that shows its days and one that does not (`-deadline`, `-deadline-list`), the map's own texts (`-own`);
- the question accepted with each reward's picture (`quest-done-experience`, `-mana`, `-morale`, `-luck`, `-resource` with its sounds,
  `-primary`, `-secondary`, `-artifact`, `-spell`, `-creatures`, `-nothing`) and in the map's own words (`-own`), refused by Escape
  (`quest-refused`), asked at the first visit (`quest-at-once`);
- a hut without a quest (`quest-empty`) and past the deadline (`quest-expired`); a Quest Guard asked twice, passed with its sound
  and past its deadline (`quest-guard`, `-guard-done`, `-guard-expired`);
- the tent twice, a closed Border Guard and a closed Border Gate (`border-tent`, `border-guard`, `border-gate`).

What the recordings corrected in the reading: the text stands on a list's first box alone; the skills' days without a deadline;
the spell points of a reward stand in the status window at once and on the hero list's bar at its next show.
What the original's generator drew in a recording and no fact at its start tells, its sequence says (`drew`: the empty hut's
message, a pickup's sound); play draws its own.

**Not recorded:** a quest for creatures accepted (the harness's recording has no fact for stacks that leave the army; the game of
§9.98 pays gold and gives up an artifact, the engine's tests the stacks); creatures without room and levels after a reward
(both dialogs have recordings of their own, `clients/map/army` and the sequences `level-up-*`; the game shows both after a quest); the empty messages'
second and third text (the same box by another draw).

### 9.98 In play

- **The facts.** `engine::errands::Errand` goes with the visit (`Visit::errand`): the object the events tell of
  (`QuestShown`, or `OfferOpened` of a quest in the log), its log's quest, its seer (`Known::Seer`), its reward, the question's
  own text and experience. The session tells the log after the events (`GameQuests`), so the errand is filled then
  (`Errand::log`) and keeps a quest its completion takes out of the log.
- **The telling** (§9.14's way): `Told::Errand` is boxes alone, `Ask::Quest` the question after the same boxes. Each visit asks
  again until the quest is gone; the answer is the player's, never the engine's default. A question no walk's visit lays
  out (asked over the map, asked again after a refused answer, after another question's answer) is worded by the seat's view
  (`errands::worded`), or no box asks it: a yes without its words would give the goods away unread. The OK shows no box: the bar, the
  hero's panel, the level-ups, the army dialog and a combination's question are the reply's, as any visit's.
- **What the engine's own rules refuse** (MCL-Q567 (b)): a hero that brings all the quest asks, where the original would take its last
  creature or lose the reward, is told so in the client's own words (`quest_visit::refused`, `clients/text/map/`: a creature left, the
  backpack full, no skill free, the spell not learnt), in a box after a first visit's proposal and in the progress text's place later;
  the engine tells which of the two rules (`QuestText::Refused`), the log's reward the rest.
- **After a guard** (a monster beside the entrance fought, joined or let go): the visit that goes on is one of its own (L4, §9.41) and
  its errand is told in it, a tent's key too.
- **A border** (`visits::border`): the tent by `KeyGained`; a closed guard or gate by the engine's walk ending beside it with
  nothing asked, since the engine tells no event for it.
- **The Quest Log's button** without a host (R-l9-2): a record's by the log its session told with each visit's walk (told in another player's turn, the next walk's), a
  recording's by its `[[quest_log]]` rows (`timeline::Took::logs`, `lit`; `Loop::logged`).
- **The mouse-over and the right press** name a visited hut's quest by the viewer's log (L3, §9.32); a hut's whose quest
  is done, or that never held one, its seer alone (`seer_hut_hint` 0x5741B0 reads the bit and the name) by `Known::Seer`
  (`engine::hover`; `MCL-STUB-160` lifted), from the first visit's end on (§9.10's `Learnt`).
- **Played:** `clients/map/games/errands.window.txt` on `errands.toml`, in a hot seat and over a server
  (`visits.online.window.sh errands`): a quest refused, asked again, taken with two levels; a guard passed; gold paid for gems;
  Archangels without room; a hut without a quest, a tent twice, its guard, a closed gate.

## L10 — The Kingdom Overview (§9.100 to §9.109)

### 9.100 What it is (L10, read 2026-12-28)

The original's window of a player's heroes and towns, opened from the map alone: the panel's button 3 or **K**
(`adventure_command` 0x409E51, its only caller). E09 T64 had read its rules in part (the town's upgrade and dismissal);
L10 read it whole: `kingdom_overview_open` 0x51E8D0, `_page` 0x51E330, `_create` 0x51FA40, `_draw` 0x51BD50, `_click`
0x51EE50, `_hover` 0x520E30, `_proc` 0x521960, the bar's callback 0x51FA20, the flags' 0x51E670, 0x51E7C0, 0x51E7F0, the
backpack's 0x522470, 0x5225D0. **No artifact and no creature moves between heroes in it**: every change is a creature
dialog's (a dismissal, an upgrade), a hire's, or a window's it opens. Built: the model `h3_map_view::overview` (`facts`,
`laid`, `open`), hosted by `h3_map_client::overview_play`, recorded by `h3-map-view overview` (`h3_map_client::overview`).
The engine told every fact but one: the day's gold, a query (§9.101).

### 9.101 What it shows

800 × 600 at (0, 0), the background and the title in the viewing player's colours. **The frame's items** in order
(0x51FA40):

- 0 `OvCast.pcx`; 197 `OvTitle.pcx` (22, 4), 702 × 20; the four empty rows 201, 401, 601, 801 `OVSlot.def` frames 0 to 3 at
  (23, 25 + 116k), 701 × 113.
- **The flagged objects:** 39 `FlagBack.pcx` (731, 45); 40 + k `FlagPort.def` (739, 47 + 57k), 50 × 50, k 0 to 6, with its
  count (`%i`, `smalfont.fnt`, right) at (739, 81 + 57k), 50 × 16; none: both hidden.
- **The mines:** 29 + r `OvMines.def` frame r (20 + 80r, 494), 68 × 54, its count 20 + r (`%d`, centred) at
  (20 + 80r, 539), 68 × 20. **The day's gold** 27 centred at (590, 539), 126 × 20 (`player_gold_income` with 1), under the
  area 28 (590, 505), 126 × 57.
- 36 `TStatBar.pcx` (9, 555) and the status line 37 (9, 556), 730 × 18, centred.
- The buttons: the flags' `OvButn4.def` 61 × 18 at x 733: 12 the first (y 4, frames 0, 1), 13 the last (466; 2, 3), 15 one
  back (24; 4, 5), 16 one on (446; 6, 7); 195 the heroes `OvButn1.def` (748, 493), 196 the towns `OvButn6.def` (748, 528),
  0x7800 the exit `OvButn1.def` frames 3, 4 (748, 563), 48 × 32 each.
- The bar 10 (4, 4), 16 × 482, `OvButn2.def` over `sliderV.pcx`; the resource bar (`resource_bar_create` with 1: the town
  screen's, items 1001 to 1015).

**A page** (0x51E330): its button disabled, the other enabled; its top row held within the rows less four, then to 0; the
bar's ticks the rows less three past four, else one, and its value; the title's labels 110 on, `medfont.fnt` centred
(Overview.txt 0 and 1 of the heroes' page, 3 to 5 of the towns'; **2, "Artifacts", is never shown**). **A row** k: its
items' ids 200 × (k + 1) and the numbers below, 116 apart.

**A hero's row** (0x51D0C8): 2 `OVSlot.def` frame 4 (5 with the backpack shown) (22, 24); 103 the large portrait (27, 30);
186 its name (97, 31); 154 + i its primary skills held to 0..99 (102 + 36i, 82), 182 + i `pskil32.def` frame i
(100 + 36i, 50); 187 `ILCK30.def`, 188 `IMRL30.def` (value + 3) at (246, 52) and (246, 77); **its stacks closed up** side by
side, 36 apart from (28, 101): 105 + slot `cprsmall.def` frame creature + 2, 112 + slot its count (`tiny.fnt`, right); 193
`un32.def` (398, 30); 189 `pskil32.def` 4 (352, 29) and 190 the experience (346, 49), in thousands from 10 000 (`%dk`); 191
`pskil32.def` 5 (302, 29) and 192 the spell points with their most (294, 49); 158 + i `secsk32.def` (433 + 36i, 29); 139 the
label (GENRLTXT 259) (294, 71); then **one page of artifacts**: 119 + i `artifact.def` (292 + 48i, 90), 44 × 44, the worn
positions 0 to 8 or 9 to 17 (**the nineteenth, the fifth misc, on neither: MCL-Q572**), one without an artifact hidden; or
130 + i eight of the backpack from its place on, round, at (316 + 48i, 90) with the arrows 194 (291, 90) and 195 (697, 90);
last the pages' buttons 128, 129, 138 `OvButn3.def` 108 × 16 at (386, 70), (498, 70), (610, 70), the current one selected,
their captions GENRLTXT 260, 262, 263.

**A town's row** (0x51BFC3): 2 frame 6; 3 its name (96, 32); 4 `itpt.def` (27, 30), the town list's picture; 51 `itmtl.def`
(91, 55), 52 `itmcl.def` (133, 55; frame 3 no fort); 68 its day's gold (180, 77); 53 the garrison hero's portrait (265, 30),
5 + slot the garrison's stacks (its hero's army where one stands) 336 + (0, 36, 72, 108; 18, 54, 90 on the second line, 37
below), 12 + slot their counts; 48 and 54 + slot, 61 + slot the visitor's from 497 and 568, **whoever stands on the entrance**
(+0x10: an ally's hero too, 0x51C6DA); 97 and 47 the labels (GENRLTXT 266, 267); then each dwelling **ever built** side by
side, 37 apart: 69 + index the creature (78 + 37k, 102) and 83 + index the week's growth `+%d`, 19 + index (431 + 37k, 102)
and 33 + index what is available; a Dungeon's Portal of Summoning with a creature last (99 to 102, GENRLTXT's no growth).

**Facts.** The heroes are the player's list's (a garrison hero is in none), the hero screen's facts each
(`hero::of`), the towns the view's with the town screen's answers (`GameQuery::TownScreen` for each town whose row shows:
its growths, its stacks' upgrades). The mines count by the engine's object kinds; an abandoned mine is a flag. **The
flagged objects** stand by kind where a kind is first met in the executable's records: the mines' and Lighthouses' (85,
82), the dwellings' (a dwelling of one creature its class 17 subclass, the two of four 80 and 81), the garrisons' (83, 84 the
anti-magic one), the player's Shipyards (87); within a record list the map's order (`facts::place`). **The day's gold** is
the engine's `day_income` (GAM-RES-003), told by the new `GameQuery::Income` (protocol v171, the asking player's alone).
*(The original writes 17 into the class byte of every owned dwelling of four creatures as it builds the list, 0x5208E0: a
write into the game with no effect found; not ours.)*

### 9.102 The clicks

**Either button** at its press (0x200/12 and /14, `kingdom_overview_click` 0x51EE50), a box of style 1 for the left, 4 (held)
for the right:

- A hero's: the portrait `hero_screen_show` with 1 (no Dismiss); a stack `creature_dialog` at **(119, 20)** with the hero and
  no town, the left's with its Dismiss while the army has more than one stack; so **a specialist's Upgrade** is offered as
  anywhere away from a town (`creature::open_away`, §6.71). A skill, luck, morale, a primary skill, the experience, the
  spell points, the specialty: the hero screen's texts, the last four **without their pictures**; an artifact its description
  (y 28), the Spell Book `spell_book_dialog`'s kind 2 (to look at).
- A town's: its picture answers 2, the window closes and `adventure_command` opens that town's screen; both portraits their
  hero screens, **an ally's visitor's too** (0x51F523 tests no owner; the town's own screen opens none): so the engine tells
  the town's owner what it shows (`AllySeen::Visitor`'s `AllyScreen`, protocol v171; TWN-VEW-009), read-only as an ally's
  garrison hero's (MCL-QUIRK-200); **a garrison hero's with Dismiss** (0x51F55B passes the town under him as the screen's
  no-dismiss, `hero_town_under` 0x4D7490, none for a hero on no tile; recorded), so the engine takes his dismissal
  (GAM-MAN-003, protocol v171), the town's own screen never offering it; a garrison's stack the creature dialog with the town (its Upgrade the town's alone, never the garrison
  hero's specialty: `overview::upgrade`), dismissed when no garrison hero leads it or it is not his last; **the visitor's with
  its Dismiss always, his last stack's too** (0x51F683: ADV-QUIRK-73; the engine refuses it, the fixed profile offers none);
  what a dwelling or the Portal has: the left the hire (`recruit_dialog_init_town`), the right its popup; a growth nothing.
- The buttons' helps (Overview.txt 6 to 10) by the right button alone, a disabled one's too; the resource bar's amounts,
  date and areas their Help.txt texts, either button's.

**A button** at its release (0x200/13): the pages; a row's page of artifacts; the backpack's arrows, a place on past eight
artifacts, **back only past nine and round one place fewer** (0x521BE2: the last place taken for the count, so back from the
first skips the last; **MCL-Q573**); the exit. **The flags** (0x51E7F0) by compares without a sign: with fewer than seven
kinds "last" begins above the first, the flags at the column's foot, and "one on" from the first leaves it out
(**MCL-Q574**).

**The keys** at their press (0x522177): Home, Page Up (four), End, Page Down (four), **the bar's thumb left where it was**
(**MCL-Q575**) and its value too, until a page's or an artifacts' button (0x521B09, 0x521B33, 0x521B5F: the page run anew)
sets it, undrawn: the lower arrow after End jumps to the second row, after End and a Misc stays; with fewer than four rows
End and Page Down begin above the first and the executable reads past its lists (**MCL-Q576**: ours the first row). H, T, Enter the buttons'. Escape is no key of it.

**What a change draws.** A page's turn draws the items 100 to 999 (0x51E657), a row's change 110 to 999: **not the bar**,
whose thumb stays where it was drawn though its value is set (a press on it draws it again), and **not the background**, so
that what the old rows' slots cover beyond the empty ones stays under the new rows (frame 6 is a pixel short of 4 at the
right top, 4 of 6 at the left foot; a whole line at a row the new page has none of). A hero's screen's close (0x51EFD9,
0x51F58D) draws and shows the window whole; **the flags' moves draw it whole and show their column alone** (0x51E7E4 and
0x51E89E with 0, then (731, 45), 66 × 398: 0x521A38, 0x51E8A1), so the thumb and the leftovers go with the next change that
shows the window (a page, a row's change, a key: 0x51E316); a creature dialog's and a hire's close the rows, **a hire's alone
the resource bar too** (0x51F714), so an Upgrade's gold stays unpaid on it; a box's nothing. While a hire runs the exit's
button shows disabled (its Recruit has the exit's id, 0x7800). **The Daily Income is written once**, as the window opens
(0x51ECA2). Recorded: `scroll/towns`, `stale`, `creatures/upgraded`, `hire/hire`; **MCL-Q579**. `Open`'s `drawn_bar`, `under`,
`unshown`, `hiring` and `After` hold it.

**Kept** from one opening to the next (0x69CC54, 0x69CC58, whoever opens it): the page and both top rows; the artifacts'
pages and the backpacks' places begin anew (**MCL-Q577**: a hot seat's players share them).

### 9.103 The hover

`kingdom_overview_hover` 0x520E30 at a move onto another item than the last (a hidden item
and a disabled button take the mouse: the current page's names itself, recorded): the hero screen's hints (HEROSCRN) for a hero's items, "View %s Info" with a stack's plural or
what a town sells' singular, an artifact's name, GENRLTXT 589 over a growth, a hero's name and class over both portraits of
a town's row; Overview.txt 11 to 15 for the pages' and the artifacts' buttons; the mines' names; a flag's: its creature's
plural, the executable's own "Elementals" and "Golems" (0x681850, 0x681848), "Lighthouse", the garrison's object's name,
"Abandoned Mine", the Shipyard's; GENRLTXT 256 over the income; the resource bar's hints; else the empty line. **Over an
empty row more than one past the last it stays as it was** (0x520E85). The row, the hall, the fort, a town's picture and the
exit: empty.

### 9.104 The model

`overview::of` (`facts.rs`) reads the kingdom from the view and the answers; `frame` and `page` (`laid.rs`) lay the items
out; `Open` (`open.rs`) holds the page, the rows, the tabs, the flags' place, the status line and what shows over it
(`Child`: a box, a creature dialog, a popup), and answers each input for its host: a box to lay out, an engine's command, a
hero's screen, a book, a hire, a town, the close. The keyed answers write no hover (the original's loop reads the mouse at
its next move). `creature::Whose::Unled` is the hero's army a town's creature dialog shows without its hero.
*Provisional:* the wheel moves the bar as the client's other lists' do.

### 9.105 In play

The timeline asks the window (`Loop::kingdom_asked`) where its host takes it (`Hosted::kingdoms`), else its notice
(a record's view has no kingdom): the map stands under it, updated whole at its close as after a town's screen; closed for
a town, that town's screen opens from black (`Closing`, `town_play::BLACK`), asked by its entrance (`reach::OverviewTown`: the
original keeps the town's number, 0x51F508), for the map's list keeps a town lost on another's turn until the player's next
day; none opened, the map fades in. `overview_play::Overview` keeps the session lent at each call: the view read again after
every change, each shown town's screen's facts asked once and after each change, a server's as they come (the row meanwhile
the view's), the day's gold asked at the opening alone. Over it: the hero screen without Dismiss (a garrison hero's with it,
but for a hero of its list on a town's entrance: `hero_play::visitors`, 0x4E1A6B), the book, M6's hire
(`TownCommand::Recruit`). **On another player's turn** everything shows and nothing changes: the creature dialogs' buttons
but the OK disabled, the hire read-only; a town or a hero lost meanwhile leaves the rows at the next pass. **Its fades** (0x602C50, 0x5FF460): the map's out (½ at 50 ms, ¼ at 100, black at
150), the window's in (¼, ½ at 200, whole at 250), its own out likewise, then the map's in or the town's; an error or the
turn's end closes it at once. No freeze: its own assets decode under the map's fade.

**The original's slips are not play's** (the user, 2026-12-29, MCL-Q573 to Q575, Q578 and Q579, each (b)): the fixed profile
(`Fixed::bugs`) goes back in a backpack as on, leaves the flags' list while every kind shows, takes the bar with the keys,
shows a dwelling of four creatures as itself and draws the window whole at each change; the original's profile, the
recordings', does as §9.102 says. In both: the fifth misc position on no page (Q572), the first row where the executable
reads past its lists (Q576), the page and rows kept whoever opens it (Q577), the Daily Income the opening's.

**Sounds:** none of its functions starts a sample (`docs/exe/sounds.toml` lists no call site in 0x51BD50 to 0x5225D0); its
buttons press through `h3-ui`'s standard button (`button.wav`), as the windows' over it.

### 9.106 The recordings

`clients/map/overview/set.toml` (`h3map.py overview`, `h3overview.py`; the runbook's "The Kingdom Overview"):
**17 runs, 155 shots, each the whole screen exact twice** (2026-12-29), three situations. One staging gives a run's
shots, the clock frozen from the fade in's end and stepped after each input:

- `overview-full` (Red's five towns, seven heroes and nine kinds of flags): the hovers of a hero's row and of the frame
  (`heroes`), the three pages of artifacts and the backpack's place (`artifacts`), the bar, the four keys and the pages
  (`scroll`), what the artifacts' and the flags' buttons leave of a stale bar (`stale`), the boxes of both buttons
  (`boxes`), a stack's dialog, its Dismiss and a specialist's Upgrade (`creatures`), a hero's screen and book over it
  (`over`), a town's row, its hovers and its stacks (`towns`, `town-creatures`), a hire
  (`hire`), a visitor's and a garrison hero's screens (`town-heroes`), a town's picture (`leave`), what is kept from one
  opening to the next (`memory`), the flags' moves (`flags`).
- `overview-few` (two heroes, one town, one flag): the empty rows, the flags' moves with fewer than seven, a bar without a
  range (`few`), the Portal of Summoning's creature, its popup and its hire (`portal`).
- `overview-ally` (an ally's hero on the own town's entrance): its row, and its stacks' dialogs.

**What the recordings corrected** in the first reading: a disabled button takes the hover; the dwellings of four creatures show
as one's (MCL-QUIRK-146); what a page's turn leaves (§9.102, MCL-Q579); the resource bar unpaid after an Upgrade; the exit
disabled while a hire runs; a garrison hero's Dismiss; an artifacts' page leaves the bar alone; the mouse hovers a creature
dialog again after its question's No; nothing hovers at the release of the press that opened a window.

**Not recorded:** End and Page Down with fewer than four rows (the executable reads past its lists, MCL-Q576); the fades (the
clock stands from the fade in's end; their marks read, 0x602C50, the other windows'); the ally's visitor's hero screen whole:
seen the same but for two known things, the Tactics button (MCL-QUIRK-200) and the experience, which each game draws for
itself.

### 9.107 The game

`clients/map/games/overview.window.txt`, on `overview-full` in a hot seat of one: K, End, the Overlord's misc page, Gelu's
Archers made Sharpshooters by his specialty, his Monks dismissed, T, a hire, a visitor's hero screen, a town's picture to that
town's screen and back to the map, the button: the towns' page where it was left. `overview.online.window.sh`, on
`overview-few` against a local server: the same of a seat, its commands in the server's journal, nothing else sent.

## L11 — Sounds and small ones (§9.110 to §9.119)

2026-12-29, builder L11. Eleven small items, each its own section; what each sounds is in its "Sounds:" line.

### 9.110 A battle's start sound and its track (MCL-Q96 (a))

- **Read:** `battle_start` 0x462A20 draws `random_between(1, 8) - 1` for `battle%02d.wav` (0x462AEF) and
  `random_between(1, 4)` for `combat%02d` (0x46305A) from the C library's generator, which the game seeds with
  the clock: any of the eight and of the four, anew for each battle, in no order a player could know.
- **Built:** `h3_map_client::battles::Battles::opening`: the opening's seed mixed from the client's own picks'
  seed (`Live::picks`, the game's; a record's 0) and the battle's number, so each battle of a game has its own
  and what is loaded ahead (`Loading`, `Player::ahead`) is what plays. With it go Eagle Eye's boxes' pickup
  sounds (`h3_view::eagle_eye::pickups`, the same seed: always the same row before). Before, every battle
  opened with seed 0: one start sound, and `COMBAT04`.
- **Sounds:** `BATTLE00` to `07`, `COMBAT01` to `04` (the ledger's 0x462B0A, 0x463085: built before, now drawn).

### 9.111 Enter on the map (MCL-Q108 (a))

- **Read:** `adventure_key_down` 0x408C40, scan code 28 (0x409606), by the screen player's record
  (`game_screen_player` 0x4CE9B0), in this order:

| What is selected | What Enter does |
|---|---|
| a town (+0x3F) | its screen: `hero_move_loop` 0x407B80 with the manager's +0x40 at 3 (0x408204) |
| nothing | nothing |
| a hero lifted off its tile (the manager's +0x20C: after a choice, a walk, a step) | its screen (+0x40 at 2, 0x408301) |
| a hero standing on it (a scroll, the minimap or a screen put it back) | chosen again, as Space does (0x40968E to 0x40970A): Move Hero disabled, a path shown cleared and the view drawn, `hero_select` with 0, not-here, 1: the view centred on it, its path made again |

  The recording that opened the question had the view scrolled off the hero: "it moved the view".
  On another player's turn (the not-here flag) the same screens; the hero is chosen for the viewer
  alone, nothing cleared (0x409662).
- **Built:** `timeline/enter.rs` (`Loop::enter`, a box's OK's key with no box open), the key table's
  `open-selected` (Enter; `Command::Open`), Space's first half shared (`Loop::stand_up`). The keypad's Enter is
  Enter everywhere (`h3-sdl`: one scan code, as the original reads it).
- **Play's view opens with its hero lifted** (`Hosted::lifted`), as the turn's start leaves it (`hero_select`
  from 0x40778C and 0x4CCAB4): the first Enter of a game opens the hero's screen, where ours chose the hero
  again. A recording's view, set through the minimap, has the hero put back.
- **Recorded:** `key-enter` (the hero chosen again twice, the second time with a path shown): ours the same timeline
  and 0 pixels in its nine frames. `key-enter-hero` (the hero chosen again, then its screen opened by the key,
  closed by Escape), against play: the map before and after but for the heroes' flags (their step counted from
  another moment) and the status bar's hint, which play shows again (MCL-Q22 (b)); the screen but for the First Aid
  Tent the start's roll gave the original's hero (GAM-SET-001).
- **T, read on the way and built too** (scan code 20, 0x40953D): the player's next town chosen
  (`next_town_find` 0x4BAB40: the first with none selected, else the one after it, round to the first; an
  ally's, in no list of the player's, nothing), with what a click on its slot does: Move Hero disabled, a
  shown path cleared, `town_select`. `Loop::next_town`, the key table's `next-town`; on another player's turn
  the viewer's own, as Next Hero. P, I and D came with L8.
- **N and L, read and built** (scan codes 49, 0x409359, and 38, 0x4093C9; `MCL-STUB-184` lifted): in a multiplayer game
  (`game_is_multiplayer` 0x4CEC90: a network game or a hot seat) nothing, whosever turn it is else; a question of
  style 2 (GENRLTXT 68, the same as Restart's, and 69), whose OK sets `screen_request` 0x6976D8 to 101 or 102 and ends
  play: New Game's menu, Load Game's. `Loop::ask_leave`, `Loop::left_for`, `End::NewGame` beside `End::Load`; the key
  table's `new-game` and `load-game`.
- **Sounds:** the terrain's music and the surroundings at the choice, as every choice of a hero or town; the
  screens' own.

### 9.112 A visit's end asks for the music again (0x4AAB70)

- **Read:** `visit_and_update` 0x4AAAA0 ends, after its redraws, with `music_resume` 0x59AC00 where the sound
  manager's +0x8C is 0: the track the music's thread opened last asked for again. The flag is set as a stream
  opens (0x59A9CF) and cleared by `music_stop_fade` alone (0x59B27F), so a track or a battle's tune that ends
  by itself leaves it set. It is clear after a fade with nothing to follow: a hot seat's cover
  (`music_fade_out` 0x59B010, from 0x4CA8CD), a network game's turn window (0x419CAE), a lost focus's stub, a
  music setting of 0.
- **Built:** `Sound::visit_end` from `Loop::visit_redraws`: after a cover's fade with nothing asked since, the
  track it closed. The turn's start asks for its terrain's track right after the cover, so on a map it is
  heard only where the view opens on rock (no track). The setting of 0 and the focus stay the window's, which
  asks again as they end (§8.53).
- **Sounds:** the ledger's 0x4AAB70 `built`: no row of this lane is `missing` any more.

### 9.113 A music track begins at once

- **Read:** `music_thread` 0x59A840 opens the pending track's file (0x59A9F4) and starts its stream in the
  same breath (0x59AB2F); the fade in follows. Miles decodes as it plays.
- **Ours until now** decoded a track whole before the music could open it: about 180 ms for two minutes of it,
  a silence between two tracks and at a map's start that the original has not; a battle waited for the
  threads still decoding.
- **Built:** `h3_battle_client::tracks`: a track is read on a thread of its own, its length counted from
  its frames' headers, its first two seconds decoded and handed over (`Decoding::take`), the rest sent two seconds at
  a time while it plays. `HostSound::open_track` keeps it; the model of the music's thread (`h3_ui::music`)
  needs the length alone, so nothing of it changed. The map's library, the battle's, and the shell's three
  tracks use it; while a track is being opened the window's wait is at most 5 ms, so the music begins at the
  pass after its first part came. Nothing in the loop decodes or waits: the parts come faster than they are heard.
- **Measured** (§9.117's table).
- **A computer's turn** plays by the same path: its `AITheme0` to `2` asked at the turn's start is opened as
  every track, one battle's return in it too (`computer_turn_music` 0x4C6FB6).
- **Sounds:** every track of the installation; the gate's `sounds` check decodes each to its end.

### 9.114 The roads' step sounds, an option (MCL-Q11 (c))

- **The original** loads `horse00` to `horse10` alone and plays the step sound of the terrain whatever the tile
  (§3.11). `Heroes3.snd` holds `HORSE20` to `27` and `29` too: each terrain's with more footsteps (the user's
  ear, 2026-11-27), none for water.
- **The option** (the user, 2026-12-28: wanted, off by default): `road_step_sounds = true` in `settings.toml`'s
  `[sound]`, beside `wait_for_sounds`. A walk then sounds as the road's where the hero's tile has a road, and
  turns from one to the other where a road begins or ends, at the lifted hero's frame 0 or its next wrap, as the
  terrain's step sound turns. The music, a boat, a flyer and the direction keys' silent steps are as ever.
- **Built:** the tables' `road_step` by terrain (`base.toml`), `SoundRules::roads`, `TileSounds::road`,
  `Sound::on_roads` (off unless play tells it: every comparison has the original's), `switches::Sounds`; the
  nine samples are decoded only with the option on. `--wait-for-sounds` on the command line lies over the file's
  own word alone (`Sounds::waiting`): the roads' stays as the file has it.
- **Sounds:** `HORSE20` to `27`, `29`, the client's own use of the game's files: no site of the executable plays
  them, so no row of the ledger.

### 9.115 A game the server does not host (MCL-Q127 (b))

*Built twice in one night; M8's stays (design-m8 §8.71: Join's box, then the reason's), this one's single box went at the join. The two reasons are
the same in both.*

- **The original** ends the Multiplayer dialog with no box when a session cannot be opened (recorded,
  `net-host`'s `open-refused`), and ours did the same, the reason on standard error alone: met at once by a
  player whose two unfinished games are still held for his address (the inbox, 2026-12-22).
- **Built** (the user, 2026-12-22 and 2026-12-28: a box in the client's words, as Join's refusal has):
  `Told::NotHosted(Some(reason))`: one box saying why over the dialog's second stage, which stays, its network
  open again after it. The reasons: as many games as the server takes, or as this address may have
  (`TooManyGames`); no game of a player's own (`NoSuchRules`, or no rules for hosts' maps at all); an account
  needed; the server closing; a name it does not take; no saves for a load. A link gone since the press is
  the connection's box. `Told::NotHosted(None)`, the dialog ended with no word, is the comparisons' alone.
- **Sounds:** the box's OK's press, as every button's.

### 9.116 The walker's pose at a hot seat's start and after unseen moves (MCL-Q82)

- **Read:** the pose is the adventure manager's +0x1FC, the group the lifted hero is drawn in. The view draws it
  while +0x1EC is set (`view_objects_pass` 0x411301 to 0x41149B, the shadows' 0x411A34). Everything that sets
  +0x1EC writes the group first by the facing of the hero it lifts: `hero_select` (0x417CF6, then 0x417E3D or
  0x41801F), a step (0x4808AA, 0x480922), a boat boarded or left (0x4A10F9, 0x49E709); `adventure_hero_stop`
  clears it (0x417752). Another player's step shown again (0x49A880) sets it before the group, but nothing is
  drawn until 0x480380 wrote that. At a human's start `player_turn_start` puts the old hero back (`hero_deselect`
  0x4CCA94), then selects (0x4CCAB4).
- **So nothing shows another pose than ours.** What the four `seat-defend-*` comparisons listed is that word in
  memory between two lifts: left from before the sequence began, or by a computer's hero's moves out of the
  viewer's sight. No frame of them differs by it. In play the moves another player's hero makes unseen are
  not told to the viewer, and must not be. Nothing to build; the gap files say why.
- **Sounds:** none.

### 9.117 The minimap's drag, and a track's begin, measured

- **How:** the left button held on the minimap through moves sent at a fixed pace, there and back, the minimap's
  part of the screen read meanwhile as fast as it goes: how many places of the view's frame show, and how long
  one stands (a small X program of the measuring, not kept; `h3play.py`'s `drag` sends the same moves). The small
  `game-play` map, on a machine of two cores with six to nine jobs besides, so only the ratios count.
- **What was slow:** not the drawing. While the button is held the map stands still (§4.14: no idle step), so
  after each move the window's look for the map's next change ran its whole ten minutes, a millisecond of the
  timeline at a time: 210 ms of the processor's time at a move, 600 to 700 ms by the clock there, with nothing
  shown meanwhile. L3 met the same look under a held popup, and its cure is the joined one: in play the window
  looks half a second past the clock at a time (`window/ahead.rs`).

| 240 moves 10 ms apart, there and back (2.4 s) | Places shown | The longest one stood |
|---|---|---|
| the original (under Wine, in real time, the same machine), twice | 94, 102 | 86, 46 ms |
| ours before, four times | 52, 33, 56, 21 | 600 to 658 ms |
| 80 moves 40 ms apart: the original | 78 | 86 ms |
| the same, ours before, twice | 13, 15 | 653, 713 ms |
| 10 ms apart, ours now (the joined build, ten jobs besides), twice | 71, 62 | 80, 70 ms |
| 40 ms apart, ours now | 73 | 102 ms |

- **The original's** loop draws the minimap and the view at every move it finds in its queue and waits for
  nothing (§4.14); ours takes the moves that came since its last pass as one and draws once a pass, so it is
  never behind by more than the frame it is making.
- **A track's begin:** the queue's figure was about 180 ms after the request, the time of its decoding. Now the
  map's first track is heard in the pass that asks it (both at 70 ms of the view's clock), and a track asked over
  another at the end of that one's fade (1 s, the original's).

### 9.118 The arrows a Castle Gate leaves (`MCL-STUB-212`), an ally's visitor at a town event's building (`MCL-STUB-219`)

- **The arrows. Read:** `hero_relocate` selects its hero with `hero_select`'s last flag clear, which skips both the
  clearing of the path shown (+0x4C, 0x417B5B) and its making again (0x417F64). With no visitor in the town
  shown last nothing is chosen at the close, so the arrows laid from the old entrance stay on the map, Move
  Hero as it was, until the next choice. They are drawn alone: a click on the selected hero's own destination
  (its +0x35 and +0x39, 0x40A9AE to 0x40A9CE) counts as the second and `hero_move_loop` makes the path from where
  the hero stands (0x407D4E, 0x407DA9), so it walks there at once by its true way; Move Hero's button the same.
  The arrows may be another hero's than the one the gate sent: their end is then a first click, whose path is
  shown, and Move Hero without a destination does nothing (0x407C22 to 0x407C30).
- **Built:** the path kept where the gate alone selects (`Loop::sent`, `Loop::choose_unshown`), known by its
  first arrow (`Loop::strayed`: no neighbour of the hero's tile the way it says), never walked along: the hero's
  destination clicked, or Move Hero (`Loop::move_strayed`), makes the path from its tile first and walks it, over
  a server once the way is told. The hero stands on the entrance, not lifted
  (`adventure_hero_stop` at the relocation's end), so Space and Enter choose it again.
- **Against `gate-arrows`, in play:** from the town's close on the map with the arrows left, and after the walk, but
  for the flag's step, the gold's digit (the start's random bonus) and the hint after the walk (MCL-Q22 (b)).
- **The visitor. Read** (§7.95): every box of `town_visit_buildings` but the Vortex's, and the Academy's level-up,
  go to the hero's owner human here, in the town's owner's turn too.
- **Built:** the host lends a hot seat's viewer what the other humans' seats were told of their own heroes by the
  command whose events tell a town event's build in the viewer's towns (`Seats::lent`, `engine::Live::lent`, by the
  message's number); `town::fired::of` gives each building the gifts of its own kind (the Stables' mark, a
  primary skill, the experience: another seat's record tells no build, and a town has one of each kind).
  Nothing is lent over a server, whose client holds its own seat's frames alone (`docs/06-security.md`).
- **The level-up** the Academy gave an ally's hero stood a hot seat still: its owner alone may act
  (GAM-DEC-002), so the owner's view stayed after its End Turn, waiting for a turn that was the other's, and in
  the other's view no box asked the level-up. The view shown is now that of whose turn runs (`Seats::viewer`),
  the level-up in its owner's colours, answered through its seat (`window/opened.rs`, `held`).
- **When it opens. Read:** the experience comes right after the Academy's box and the level-ups with it
  (`town_visit_buildings` 0x5BDC46, then `hero_gain_experience` 0x5BDC63), inside the build (0x5C0053), so before
  the building's box (0x5C0090), the creatures' (0x5C01B9), the events after it and the start's redraw: a hot
  seat's over what its cover left. The viewer's own hero's the same.
- **Built** (`timeline/learnt.rs`): the host tells which boxes laid out give experience (`Hosted::learning`, the
  Academy's by `EventBox::learns`). At the close of one the loop asks (`Loop::learnt_asked`): the level-up the game
  holds open opens there (`opened::over`), the start's rest after its last, or with none held the rest at once
  (`Hosted::unlearnt`). An own hero's status takes the engine's facts from the level-up's close on.
- **Sounds:** the boxes' and the level-up's own (`nwherolv`).

### 9.119 The harness, and another human's turn's window (`MCL-STUB-223`)

- **Another human's turn in a server's game** (design-m7 §7.107 has the reading, 0x453537 to 0x4535F9): the line
  over the crest and the player's name under it, `status::turn_window`; the name the seat's
  (`MapArt::player_names`), his colour's without one, as the chat's. A hot seat's turn shown again (MCL-Q97 (b))
  has them too, its panel being built for a human. A computer's has neither. **Sounds:** none.
- `test_h3play` reads a runner's file in parts (`== begun`, `== loaded`: L2's `computers-saved`), which it took
  for a play of its own.
- `h3play.py`'s verb `drag`: the left button held through a row of moves 10 ms apart.

### 9.116 A price too dear and a Cartographer bought (L5b, `MCL-STUB-166` lifted)

- **Read:** each a box of style 1 without a picture, before the question and before the status window's change:
  a Cartographer (`visit_object`'s case 13) whose kind the current player bought (the kind's byte at game +0x4E372,
  0x4A8A2F) ADVEVENT 24, else with less than 1 000 gold (0x4A8A7A) 28; a School of Magic (0x4A33E0) with less 73, one of
  War (0x4A7A40, the same code) 160, both after the hero's mark (72, 159: §9.51) and the team's kind mark; the Tree of
  Knowledge (0x4A6710) 150 for its gold, 152 for its gems. No sound of their own but the visit's (`visit_sound`).
- **The engine** (`cross-lane`): a bought Cartographer's visit tells its owner `NothingGained` with `Visited` (ADV-VIS-001);
  the prices were told since E08 (`OfferRefused`).
- **The client:** `Ask::Dear` (a question that asks nothing, as the Tree's `poor`), chosen in play by `OfferRefused`
  (`engine::visits::shown`; the Tree's price by what its visit taught, `Taught::Price`), in a recording by the kingdom's
  resources (`Ask::of`, the School of War's question too); the bought Cartographer `Find::asked`'s. The map's hint tells no bought
  kind, so a recording's comes by `[hover]`'s `refused` (4) and a situation's `visits` writes it by `visited`.

**Sounds:** none new.

### 9.117 A computer ally's request for resources (L5b, `MCL-STUB-152` lifted)

- **Read** (`ai_ally_resource_share` 0x429110, whole): the request is the gift's second half. With no share above 0 the
  function ends (0x429273), so **who is given nothing is asked nothing**. For a human ally each resource whose means are
  below the giver's demand (the share negative, 0x4294FB; for gold and the rest alike) is asked for, **without an
  amount**: on this machine all in one box after the gift's own has closed, GENRLTXT 360 (the asker's colour, the
  resource) for one, 361 (the colour) for several, each picture without a caption; it closes by itself after 15 s only
  while the turns are timed (0x429741). To another machine message 1075 for each (0x429574), its box
  `network_gift_asked` 0x406A20's: 360, one picture, 15 s, timed or not. No answer is read: the player gives at a
  Marketplace, or does not.
- **The engine** (`cross-lane`, ADV-MKT-009, CPU-TWN-015 amended): the computer's market window takes one more answer,
  `MarketAnswer::Ask { resource, to }`, valid for a computer asking a human of its team alone; it moves nothing and tells
  `ResourceAsked { player, from, resource }` to the asked player only (docs/06-security.md). **Both variants** ask by their
  own record of their own needs, which holds nothing hidden from them; a human's seat the policy plays asks nobody.
- **The client:** `h3_map_view::ending`'s `Fact::Asked`, gathered and closed as the gift's (`Words::boxes`, `Words::fact`,
  `Words::timed`). Its name is the asker's as every box here names a player (a hot seat's typed one, else the colour's).
- **When (`MCL-STUB-167`):** the original shows both boxes in the middle of the giver's turn (0x4294E8, 0x42976A), which waits for them; ours, since
  M6 T9, when the viewer's next turn shows, so after that day's events' boxes; over a server too where both turns arrive together,
  as a server's computers' do. The same boxes, in another place.
- **Found on the way:** the gift's box on one machine showed three resources at most, `message_box`'s; the original's is
  `message_box_pictures` 0x4F7690's, up to eight, its text centred. Both boxes are laid out so now (`Notice::listed`).

**Sounds:** none of their own (`message_box_pictures` plays none).

## L12 — Records, and what was never recorded (§9.120 to §9.129)

### 9.120 A box's pictures over every window (`MCL-STUB-161` lifted)

`choice_frame_popup` 0x4F0B20 (§9.34) belongs to the message box, not to the map: every window that opens one has it.
`h3_ui::message::Open` holds it now (`with_helps`: what each picture tells, by its slot; `help`, `hold`, `describes`,
`boxes`): the right press over a picture's hidden frame, the text over the box, the mouse hidden, no other input until the
right button's release or a left press or release, which does nothing more (`popup_run_held` 0x602A40); while the mouse holds a
button its own loop drops the press. The texts are `popup::pictures`'.

| Over | Boxes with a picture |
|---|---|
| the hero screen, the meeting | a skill's, a primary skill's, luck's and morale's, a combination's question (`hero::helped`) |
| the creature dialog | the Upgrade's price: a text for each resource, all the same (`creature::Open`) |
| the spell book | a spell's own picture (`book::Book::press`) |
| the Kingdom Overview | a hero's skill's, luck's and morale's (`overview::Child::Box`) |
| the town screen | a visit's (the Academy's experience; the Mana Vortex' box shows none), an event's resources, the guild's offer of a spell book (`town::sequence::Screen::help_input`; its host lays the frame, `give_help`) |
| any dialog a gift comes over | the resource sent (`dialogs::Over`): the box's own 15 s stand still while its text is held |

The Altar's, the University's and the Hill Fort's boxes show no picture.

**The town's recording corrected ours twice** (`dungeon-box-help`): a box of one picture is laid out by `message::layout`,
whose picture has the executable's id 0xFFFF and not a slot's, so its frame was not found; and a right press beside the
picture is the box's too, no longer the town's under it (it opened a dwelling's popup over the box).

### 9.121 A timed event that takes more than there is (MCL-Q86)

Read already (E24-design-m7 §7.45): `apply_timed_event` 0x4CD710 adds each amount, sets the player's to 0 where it falls below, and
the box pictures the change made. A hot seat's cover (`paint::timed_events`) did the sum without the floor, so the bar would
show an amount below 0 and the box the map's own number; it takes the change as the town events' box does
(`town_events::change_made`), event after event. Its box is the town events' too (`town_events::message`): one, the event's own
text or none over a picture for each change. An event with neither text nor resources opens no box here (the original's empty
one is a slip, the user's word).

### 9.122 Town Portal to an ally's town

**Recorded, nothing to mend.** Below Advanced, with no town of the caster's own and an enemy's nearer, it lands on the ally's
(`cast-portal-ally`): as on one's own (§6.25 of E24-design-m6), the view dissolved into the new corner, the points 1760 to 1460 and the cost at the
dissolve's end, no box, no town screen. From Advanced the list (§6.28) names the team's towns in the game's order, the ally's
among the caster's own and none of an enemy's (`cast-portal-list-ally`). The engine's TWN-TPT-001 and -002, read at E09 T73, say the same.

### 9.123 Dimension Door from a boat

**Recorded, nothing to mend.** The dialog's cursor over water and over the hero's own tile is the door's, over land too; a click
on water takes the hero there in the boat (`cast-door-afloat`), one on land is refused with GENRLTXT 71 and charged at the
box's close, 300 points, the cost and the day's door (`cast-door-afloat-land`), as one from land onto water is (§6.27 of E24-design-m6).

### 9.124 What a record tells its player

- **An open decision** (MCL-Q41 (a), `MCL-STUB-15` lifted). Since protocol v123 a seat's frames carry its open decision whole
  after a command's events (`ServerMessage::GameDecision`). The record player reads it at a visit
  (`engine::Visit::decision`): a chest's, a school's, a Pandora's Box' question shows both parts with their amounts whichever was
  taken, and an offer the player declined is asked and answered No (`engine::visits`' `declined`), a mine's, a bank's, a
  dwelling's and a guarded pile's guards among them. Nothing on the wire changed. A record older than v123 shows what it
  did.
- **Who is a computer** (MCL-Q83 (a)). `h3 adventure run --script` takes `--humans <colours>`: every other player of the script is
  a computer in the replay it writes, and so in `h3-server record`'s (`Player::human`), whose battle against a human then
  greys no Auto Combat. The harness names them: a hot seat's names, else Red (`h3map.py`'s `humans_of`).
- **The last town's boxes** (`MCL-STUB-4` lifted): the days left (`DaysLeft`, ARRAYTXT 128 and 129) at the turn's start and
  the warning (`LastTownLost`, GENRLTXT 7) at the original's next test of the scenario after what took the town
  (`Loop::town_test`), which the record player closes as any other box.
- **A battle another begins against the viewer** (`MCL-STUB-16` lifted), whoever plays the attacker: the attacker's walk, the
  switch, the battle, then what it changed; no cover and no box, since one seat watches (`Painter::played_defends`). A
  battle the record ends before its winner stays out.
- **An object added in play, on the map's own file** (`MCL-STUB-70` lifted; the test tooling's drawing): a creature month's
  monster and a dug hole are numbered on after the file's objects (`engine::Grown`), found by type and anchor before the
  file's, and the painter takes them as it takes a told one (`Painter::grow`); one the viewer sees only later comes with
  the reveal that shows it.

**Sounds:** none new: a held text plays none, the battles' and boxes' are played already.
