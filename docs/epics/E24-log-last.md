# E24 log, the last task: done increments in full

The full record of E24's last task (L1 to L12; the sub-lane `map-client-sub1`). **Not start-of-session reading:** the
epic file keeps one line per done increment; read the matching section here when a task builds on an earlier one or a
decision is questioned.

## L0 — T0, the list with the user (2026-12-28)

The user, 23:00 and 23:26: finish the whole list, the work spread over sub-agents in parallel (the holidays' token allowance;
"one agent at a time" and "no large sub-agents in parallel" lifted for this run, packages kept sensible). His answers:

- **`cross-lane` consent for the whole list:** engine, wire and server (L5, L6, L7, L9), the client lane's crates (L2, L11),
  ADR-0016 point 6 amended for MCL-Q44 (a), **and the three items that waited for other lanes** are built here too: the town
  list's order (`MCL-STUB-216`, town), an ally's request for resources (`MCL-STUB-152`, ai), a map battle's obstacles
  (MCL-Q49 (a), battle). Those lanes are told in their inboxes.
- **He merges every pull request himself;** the branches are stacked so that work goes on meanwhile.
- **`HORSE2x` on a road** (L11, MCL-Q11 (c)): wanted, an option, **off by default**; the comparisons use the original's.
- The list itself stands as proposed, L1 to L12; the order is the run's: what shares code goes one after the other.

### The run's ids

| Increment | Questions | Stubs | Quirks |
|---|---|---|---|
| L1 | MCL-Q500 to Q507 | MCL-STUB-154 to -156 | MCL-QUIRK-101 to -105 |
| L2 | MCL-Q508 to Q515 | MCL-STUB-157 to -159 | MCL-QUIRK-106 to -110 |
| L3 | MCL-Q516 to Q523 | MCL-STUB-160 to -162 | MCL-QUIRK-111 to -115 |
| L4 | MCL-Q524 to Q531 | MCL-STUB-163 to -165 | MCL-QUIRK-116 to -120 |
| L5 | MCL-Q532 to Q539 | MCL-STUB-166 to -168 | MCL-QUIRK-121 to -125 |
| L6 | MCL-Q540 to Q547 | MCL-STUB-169 to -171 | MCL-QUIRK-126 to -130 |
| L7 | MCL-Q548 to Q555 | MCL-STUB-172 to -174 | MCL-QUIRK-131 to -135 |
| L8 | MCL-Q556 to Q563 | MCL-STUB-175 to -177 | MCL-QUIRK-136 to -140 |
| L9 | MCL-Q564 to Q571 | MCL-STUB-178 to -180 | MCL-QUIRK-141 to -145 |
| L10 | MCL-Q572 to Q579 | MCL-STUB-181 to -183 | MCL-QUIRK-146 to -150 |
| L11 | MCL-Q580 to Q587 | MCL-STUB-184 to -186 | MCL-QUIRK-151 to -155 |
| L12 | MCL-Q588 to Q595 | MCL-STUB-187 to -189 | MCL-QUIRK-156 to -160 |

## L1 — The visits that tell nothing

*Nothing yet.*

## L2 — The computers play in a local game

**2026-12-29, L2** (one builder, `map-client/e24-last-l2`; design §9.20 to §9.25). `MCL-STUB-5` and `MCL-STUB-13`
lifted; `cross-lane`: `h3-sim` (`Host::reseed`, `Host::remember`), `h3-protocol` (`GameSession::unwatched`), `h3-client`
(`save.rs`, `begin.rs`, `shell.rs`). No version changed: no protocol, state hash, replay or map-import version.

- **Read:** nothing new of the original; §5.34 (a computer's attack), §5.48 and design-m8 §8.53 (the music), §5.31 (a cover's
  date), design-m8 §8.20, §8.36 and §8.64 (the waiting view) hold. A siege's GENRLTXT 48 is the hot seat's cover's box, as a
  hero's: none in a game of one human (0x4CA843).
- **Built:** the computers hosted (`host/table.rs`), off the loop (`host/away.rs`), nobody at their colours for the kept
  scripted games (`--computers idle`, `h3play.py`'s default); the variant from `settings.toml`'s `[game] computer`, fixed in the
  game and its save (`computers.rs`); the memories in the save, the streams begun anew by the commands accepted; a local
  game's view waiting through the computers' turns as a server's, left at another human's (`Ended::Passed`); a computer's
  attack on the viewer, and on a hot seat's other human in the view shown (`hot_seat::Attack`), with the original's box
  (`Painter::attack_box`). *Found with it:* the cover of a hot seat's view that missed walks dated the day it was left, not
  the day that began (the resource bar and the date's window): mended (`Painter::play_seat`). *Found by
  measuring* (§9.21): the window's look ahead stood its loop still on a map with nothing moving (`window/ahead.rs`); Save ran the whole game again twice (`Dialogs::save_standing`).
- **Recorded:** nothing. What a computer's turn and a hot seat's defended battle show is recorded already (`game-ai`, `seat-new-day-ai`,
  `seat-defend-hero`, `-town`, `-garrison`, `-level`) and played by the same timeline; what the computers decide is the ai
  lane's, compared in E31.
- **Played** (`clients/map/games/`; the first three by `h3play.py run`, every frame read back exact and every change the
  headless loop's):
  - `computers.window.txt` (Red alone, attacked on day 1: its side by hand, then Auto Combat; no box; day 3) and
    `computers-days.window.txt` (six days, Blue's hero walking in sight, 97 commands: the same replay in each of three runs).
  - `computers-seat.window.txt` (Red and Blue; Tan attacks Red in Blue's view: "Red's Hero is under attack!" framed in Blue's
    colours, Red's side by Auto Combat, Blue's map back, Red's cover on day 2).
  - `computers-saved.window.sh` (the shell on `Free for All.h3m`, seven computers): saved on day 3, played on to day 5, the
    save loaded and played on as far: 804 commands each, all but Red's four the computers' and the neutrals', the same
    hash and the same seven memories.
  - *Measured* (this machine, two processors shared by ten builders): `War of the Mighty.h3m`, 144 × 144, seven computers: a day
    of theirs 0.6 s without a window, 1.5 s in it; the loop's longest stretch meanwhile 106 ms, 1 102 ms before the look ahead
    was shortened. `Elbow Room.h3m`: 0.2 s a day, 147 ms with every frame read back. A month on the largest map is 5 547
    commands.
- **Sounds:** none new; `next_player_turn` 0x4C7542 and `computer_turn_music` 0x4C6FB6 are now heard in play. The ledger's rows were
  built and stand.
- **Checks:** on the branch with L1's safety net and L9 joined (cf4f522ff): `ci-run clients` green on df07cec1d (run 52466138764),
  `ci-run engine` on 2c3b58c22 (run 52464644625; `crates/` unchanged since); two cases no window game showed have tests there:
  another human's level-up after a computer's attack in a hot seat, an attack under Quick Combat. The three window games
  again on the joined build: exact, the same hashes; `War of the Mighty.h3m` the same 912 commands, twice the same hash, another
  than before the join (L9's quest words in the state), the loop's longest stretch 58 ms. `computers-saved.window.sh` not run again. `h3map.py drawn --only` of
  `seat-defend-hero`, `-town`, `-garrison`, `-level` and `seat-new-day-ai` before the join: every frame the same; `h3play.py`'s
  tests; `exe.py check`, `cited`, `sounds --check`; `check-docs`, `check-stubs`.
- **Left:** L6's (the view on a computer's hero that stands still, the glass's level, a hero out of the fog); `CLT-S2` (a colour
  that changes hands at a load).

## L3 — The right mouse button on the adventure screen

*Nothing yet.*

## L4 — After a battle

*Nothing yet.*

## L5 — What the engine must tell: texts and lists

*Nothing yet.*

## L6 — A computer's turn as the original shows it

*Nothing yet.*

## L7 — A click or a key stops a walk

**2026-12-29, L7** (one builder, `map-client/e24-last-l7`, from L2's branch; design §9.70 to §9.76). `MCL-STUB-24` lifted (MCL-Q87
(b), MCL-Q39 (a)); `cross-lane`: `h3-adventure`, `h3-game` (a visit from beside a step of its own), `h3-protocol` (the session steps a
walk; **protocol v171**), `h3-server` (a test alone). No state hash, replay format or map-import version changed; no golden replay
moved.

- **Read:** `hero_move_loop` 0x407B80 whole from 0x407E60 to 0x4081CE (§9.70's table: what leaves the input ring unread, which kinds
  end the walk, that the message is taken, the path made again or cleared, no clock read, a visit from beside behind a reading of
  its own).
- **Built:** the session's `Walks` (`session/game/walking.rs`): `Walk` names its pace, the server steps it on the session's clock, each
  seat told what it sees as it happens and nothing of a step it sees nothing of; the timeline's `Move::stream`
  (`timeline/streamed.rs`), its reading (`engine/steps.rs`) and the window's `strides`; the local host's steps asked one at a time
  (`Table::step_walk`), its clock standing in a walk; a stop sent in the click's pass, never waited for; a view that opens in a
  walk waits for its end (`play::view_opens`); a waiting view's readings of a long record bounded (`window/grafts.rs`).
- **Recorded:** nothing new: the original's stop is `walk-queue`, `walk-stop-key`, `-press` and `-space` (exact twice since M3). Drawn
  again since the loop changed (`h3map.py drawn --only`), every frame the same: those four, `walk-1` to `-4`, `walk-follow`,
  `-points`, `-sail`, `ai-walk`, `seat-walk-in-sight`, `seat-clock-walk`, `find-pile`, `find-event`, `board-walk`, `land-walk`,
  `cast-fly`, `cast-water`, `game-walk`, `-day`, `-finds`, `-boats`, `-flags`, `battle-won` (26).
- **Played** (`h3play.py run`, every frame read back exact, every change the headless loop's): `walk-stop.window.txt` (hot seat, 157
  and 69 frames), `walk-stop.online.window.sh` at 0 ms (184 and 505) and at 60 ms each way (182 and 508), both seats' records the
  server's; `judgement-day.window.txt` whole (8 days, 16 views; one game with its script by the new `h3play.py same`, 128 commands,
  final hash 0x128a19a185a1a65c in both), `judgement-day.online.window.sh` (499). A long walk takes what it took over a local
  server (19 tiles, 2 850 ms; §9.75).
- **Sounds:** none new: a stop has none, the steps' and their end's are the walk's own (`step_end`); taken in order up to the step
  under way.
- **Checks:** CHECKS7
- **Left:** nothing of the package. A `Walk`'s pace is not in the journal: a restored game's walk goes on at Walk Speed 2's. ADR-0017
  point 13 and `docs/06-security.md`'s walk row want the server's half written in (shared paths, told to the lead).

## L8 — The adventure options, the dig, the puzzle map

*Nothing yet.*

## L9 — The quest log

(2026-12-28 and -29, builder `l9`; design-last §9.90 to §9.94; protocol v170, `cross-lane`.)

- **Read:** `quest_log_open` 0x52E430 and all it calls, its three callers, the nine quest types' lists and
  the texts' records, `quest_init` and `seer_hut_load`'s draws (13 new entries and 4 amended in
  `docs/exe/map.toml`). The window is the picture, sixteen centred rows, the bar and the OK: no quest's
  picture, no title item, no hint, no right press, no deadline, no reward.
- **Built, the engine** (`cross-lane`): **ADV-QST-014**, the quest's text variant and the seer's name drawn
  as the game is built (`AdventureState::draw_quest_words`, the setup stream's last draws; ADV-QUIRK-79:
  the original divides by zero at the 49th hut), told with the log's entries beside the hero a mission
  names where the map gives it a look of its own (`QuestLogEntry`'s `variant`, `seer`, `hero`); a player's
  world keeps them for its own log's quests alone. Three quest goldens' final hashes moved
  (`quests-guard-s1`, `quests-hut-s1`, `quests-monster-s1`: commands and checkpoints unchanged); no other
  draw or hash.
- **Built, the client:** `h3_ui::quest_log` (the window), `h3_map_view::quest_log` (the rows' texts, the
  button's state), `crate::quest_play` (hosted over the map, on another player's turn too), the hero
  screen's and the meeting's child (`hero::Child::Quests`), an ally's garrison hero's its owner's quests
  (L5's `AllySeen::Held::quests`); the button lit or put out by every visit's end as the engine's log
  stands (`Hosted::log_lit`, over L1's feed `crate::purse`). `MCL-STUB-103` and `MCL-STUB-220` lifted.
- **Recorded:** 32 recordings of six situations (`clients/map/quest-log/`, `h3quests.py`), every one exact in
  two runs under Wine: twelve quests of the types 1 to 8, seventeen, forty, long rows, none, two in the
  meeting; the bar, the OK, the keys, the right button, an expired deadline; opened by the button, by Q,
  from the hero screen and from the meeting. The visits lie where the engine lets a hero step: a Seer's
  Hut is not entered from above, so none of the situations' visited huts lies below its hero.
- **Played:** `quest-log.window.txt` (hot seat, `quests-pair`): dark before the first visit, lit at its
  end, the log by the button and by Q, from the hero screen, from both heroes of the meeting: 121 of 121
  frames exact, every expected line met. `quest-log.online.window.sh` (Red's seat in its window against a
  local server, the same map): the log on day 1 by the button and from the hero screen, on day 2 by Q,
  121 of 121 frames exact, nothing of the log sent (Red's four commands in the journal: two steps, two End
  Turns), each seat's record the server's.
- **Sounds:** the OK's `button.wav` as it goes down (`button_press` 0x4568B8, its ledger row set); the
  opening, the rows and the bar have none in the original. The button that opens it presses through the
  panel's and the screens' own.
- **Checks:** `ci-run clients` 52444112233 green on fe98521ed (the last commit of code; coverage of the pure
  crates 100 %), `ci-run engine` 52437686679 green on 9c34dfcb6 (coverage, replays, gates, bench; no
  engine code after it). Locally, since GitHub skips what needs the installation: play's tests of the
  hosted windows, the quest log, the ally's town, the hero screen and the meeting; the three quest goldens and the three shipped maps' verified; `exe.py check`, `cited`
  and `sounds --check`; the harness's `test_h3quests`; ours drawn again and the same: `quest-log` 32,
  `hero` 185, `meeting` 165, the sequence `hover-quests` (44 frames), whose hint shares its lists.
- **Questions:** MCL-Q564 (who draws a seer's name and a quest's text: the engine, as built), MCL-Q565
  (the meeting's Quest Log in a network trade: his own quests, as built).
- **Left:** nothing of the window. Beside it, seen in play and not of this package: a Seer's Hut's and a
  Quest Guard's visit still tells none of its texts (its question a notice the engine's default
  declines).

## L10 — The Kingdom Overview

*Nothing yet.*

## L11 — Sounds and small ones

*Nothing yet.*

## L12 — Records, and what was never recorded

*Nothing yet.*
