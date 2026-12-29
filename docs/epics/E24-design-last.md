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
- **A monster's zone on a teleporter's entrance** (a guarded monolith): the battle told on the monster, as where a walk stops on
  the lawn (`paint::placed`), its dissolve, then the jump. Every other entrance in a monster's zone (a mine's, a dwelling's)
  still takes the plain cut to the battle with nothing after it on the map: the fight and the rest are L4's.
- **Checked** on the eleven golden replays of the teleporters as records (`h3-server record`, `h3-map-view record`): 20 of the
  22 views play to their end. Two stop at a hero's walk after a jump by **Space**, which the record player passes over
  (`MCL-STUB-156`; play shows it).

### §9.18 Sounds, and what is left

- **Sounds:** the visits' own (`visit_sound` 0x4AB410, by class, as before); a pickup's `pickup%02d.82M` where the object is
  taken (0x4A4165 the Prison's, 0x4A5208 a Sea Chest's, the Flotsam's: checked for these classes); `telptout.wav` at a
  monolith's jump (0x41DA33).
- **Left to L5:** the "already visited" boxes of the Arena, both Schools, the Tree of Knowledge and the Library's refusal, and
  the events §9.12 and the empty Corpse, Lean-to and Wagon stand on.
- **Left:** a Seer's Hut's and a Quest Guard's boxes in play (`MCL-STUB-154`): their texts are the session's.
- **Left:** the box before a battle on a Whirlpool's exit (`MCL-STUB-155`), Space's visit in the record player (`MCL-STUB-156`).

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
  time (`window/ahead.rs`; a server's too).
- *Save.* Its screen had the engine run the whole game again, twice, for a replay the host already holds. With idle computers
  that was nothing; against seven computers a game has some 200 commands a day. Play now hands Save the host's journal and
  state (`Dialogs::save_standing`, `play::Standing`). The load still runs them again, under its loading screen.

On the thread or in the call the game is the same, however often it is had back: the streams begin anew at a human's
commands alone (tests `the_computers_play_their_turns_the_same_on_a_thread_and_in_the_call`).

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
  view reads (`Seats::others_attacked`; the kept record stays the session's). Its battle seat, hidden battle's question and
  level-up are the attacked human's (`Seats::fought_as`, `Viewed::fighter`, `Viewed::held_other`).
- **The box** in a hot seat (`Painter::attack_box`): the attacked human's name and crest, framed in the highest human's
  colours, the word by the engine's facts (`hot_seat::attacked`: a town of its at the battle's tile, but a visitor before a
  garrison's hero, fought alone, "Hero").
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

*Nothing yet.*

## L4 — After a battle (§9.40 to §9.49)

*Nothing yet.*

## L5 — What the engine must tell: texts and lists (§9.50 to §9.59)

*Nothing yet.*

## L6 — A computer's turn as the original shows it (§9.60 to §9.69)

*Nothing yet.*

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
  beside stays open once the hero stands beside it; the next `Step` makes the visit, a `Stop` leaves it. `FlyTo` (a whole walk with
  its stop, a computer's) is unchanged. The whole of a walk stepped to its end leaves what `MoveHero` leaves, bit for bit
  (tests in `h3-game`, `h3-map` and `h3-protocol`): no state hash moved.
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

## L8 — The adventure options, the dig, the puzzle map (§9.80 to §9.89)

*Nothing yet.*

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

### 9.92 What the engine tells (protocol v170, `cross-lane`)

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

## L10 — The Kingdom Overview (§9.100 to §9.109)

*Nothing yet.*

## L11 — Sounds and small ones (§9.110 to §9.119)

*Nothing yet.*

## L12 — Records, and what was never recorded (§9.120 to §9.129)

*Nothing yet.*
