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
- **Checks:** `ci-run clients` green on 63e13e9af, the last code commit (run 52441226412); `ci-run engine` green on 0e989045e (run 52408122581; `crates/`
  unchanged since); `h3map.py drawn --only` of `seat-defend-hero`, `-town`, `-garrison`, `-level` and
  `seat-new-day-ai`: every frame the same; `h3play.py`'s tests; `exe.py check`, `cited`, `sounds --check`; `check-docs`, `check-stubs`.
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

*Nothing yet.*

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
