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
  the day that began (the resource bar and the date's window): mended (`Painter::play_seat`).
- **Recorded:** nothing. What a computer's turn and a hot seat's defended battle show is recorded already (`game-ai`, `seat-new-day-ai`,
  `seat-defend-hero`, `-town`, `-garrison`, `-level`) and played by the same timeline; what the computers decide is the ai
  lane's, compared in E31.
- **Played** (`clients/map/games/`, `h3play.py run`): PLAYED
- **Sounds:** none new; `next_player_turn` 0x4C7542 and `computer_turn_music` 0x4C6FB6 are now heard in play. The ledger's rows were
  built and stand.
- **Checks:** CHECKS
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
walk; **protocol v169**), `h3-server` (a test alone). No state hash, replay format or map-import version changed; no golden replay
moved.

- **Read:** `hero_move_loop` 0x407B80 whole from 0x407E60 to 0x4081CE (§9.70's table: what leaves the input ring unread, which kinds
  end the walk, that the message is taken, the path made again or cleared, no clock read, a visit from beside behind a reading of
  its own).
- **Built:** the session's `Walks` (`session/game/walking.rs`): `Walk` names its pace, the server steps it on the session's clock, each
  seat told what it sees as it happens and nothing of a step it sees nothing of; the timeline's `Move::stream`
  (`timeline/streamed.rs`), its reading (`engine/steps.rs`) and the window's `strides`; the local host's steps asked one at a time
  (`Table::step_walk`), its clock standing in a walk; a stop sent in the click's pass, never waited for; a view that opens in a
  walk waits for its end (`play::view_opens`); a waiting view's readings of a long record bounded (`window/grafts.rs`).
- **Recorded:** nothing new: the original's stop is `walk-queue`, `walk-stop-key`, `-press` and `-space` (exact twice since M3), DRAWN
- **Played:** PLAYED
- **Sounds:** none new: a stop has none, the steps' and their end's are the walk's own (`step_end`); taken in order up to the step
  under way.
- **Checks:** CHECKS
- **Left:** nothing of the package. A `Walk`'s pace is not in the journal: a restored game's walk goes on at Walk Speed 2's. ADR-0017
  point 13 and `docs/06-security.md`'s walk row want the server's half written in (shared paths, told to the lead).

## L8 — The adventure options, the dig, the puzzle map

*Nothing yet.*

## L9 — The quest log

*Nothing yet.*

## L10 — The Kingdom Overview

*Nothing yet.*

## L11 — Sounds and small ones

*Nothing yet.*

## L12 — Records, and what was never recorded

*Nothing yet.*
