# E24 design notes, the last task

Working detail of E24's last task (`docs/epics/E24-map-client.md`, "The last task"; the sub-lane
`map-client-sub1`): its code readings, formats and layouts, as section 9 of E24's design notes. The conventions of
[`E24-design.md`](E24-design.md) hold (its addresses, the manager, each reading compared with VCMI 1.7.5 and
confirmed by captures); decisions live in the epic file, done tasks in full in [`E24-log-last.md`](E24-log-last.md).
Each increment L<n> has the sections §9.<n>0 to §9.<n>9 (L1: §9.10 to §9.19; L12: §9.120 to §9.129), under its heading.

## L1 — The visits that tell nothing (§9.10 to §9.19)

*Nothing yet.*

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

*Nothing yet.*

## L8 — The adventure options, the dig, the puzzle map (§9.80 to §9.89)

*Nothing yet.*

## L9 — The quest log (§9.90 to §9.99)

*Nothing yet.*

## L10 — The Kingdom Overview (§9.100 to §9.109)

*Nothing yet.*

## L11 — Sounds and small ones (§9.110 to §9.119)

*Nothing yet.*

## L12 — Records, and what was never recorded (§9.120 to §9.129)

*Nothing yet.*
