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

2026-12-29, builder `l1`, branch `map-client/e24-last-l1`. Design: `E24-design-last.md` §9.10 to §9.18.

- **Read** (`docs/exe/map.toml`, the ADVEVENT ids added to the summaries): the handlers of classes 12, 22, 29, 39, 49, 55, 62,
  81, 82, 86, 88 to 90, 93, 101, 103, 105, 109, 111, 113, the monoliths, `visit_and_update`, `hero_relocate`'s callers.
- **Found:** the viewer's own hero's jump through a monolith, a gate or a Whirlpool was shown nowhere in play: the hero stayed on
  the entrance and its next walk was refused (`NotNeighbour { step: 0 }`), checked with the base's client on a two-monolith map.
- **Built:** the bar follows the engine's treasury at every visit's end (`purse.rs`, `Loop::visit_redraws`); the finds of the
  classes 12, 22, 29, 39, 55, 81, 82, 86, 93, 101 (its artifact), 105, 109 (`finds/gifts.rs`), of 49, 88 to 90 and 113 (the
  refusals and the full ones too), of the Prison (62: the freed hero on the map, in the list and in the walks after it),
  ADVEVENT 2's full backpack, and of the monoliths, the gate and the Whirlpool with **the hero's jump** (`timeline/leaps.rs`,
  shared with Town Portal and Dimension Door); an object visited from beside ends its walk in play (a Corpse left the next
  walk refused); a monster's zone on a teleporter's entrance is fought on the monster.
- **Stubs:** `MCL-STUB-23` and `-25` lifted; `MCL-STUB-154` (a Seer's Hut's and a Quest Guard's boxes), `-155` (a Whirlpool's box
  before a battle on its exit) and `-156` (Space's visit in the record player) new. No question.
- **Harness:** `h3map.py` tells `[[freed]]` and `[[leap]]` of a recording's live part; `h3mem.py`'s `write_fields` skips a hero's
  own object and a boat's (anchored one column right of their tile); the parking's hint before a sequence's 0 is awaited in
  either order (`look_over_view`: a busy machine showed it before or after the first read, and the run timed out).
- **Recorded under Wine, 23 sequences, each exact twice** (the viewer's timeline and every frame, 0 pixels differing; kept files
  and `drawn.txt`): `find-wheel`, `-mystical`, `-lean-to`, `-wagon`, `-wagon-artifact`, `-well`, `-well-full`, `-shrine-again`,
  `-shrine-no-book`, `-shrine-wisdom`, `-hut-again`, `-hut-full`, `-hut-empty`, `-pickups`, `-sea`, `-full`, `-full-sea`,
  `-prison`, `-prison-crowded`, `-nowhere`, `leap-monolith`, `-gate`, `-whirlpool`. They corrected the build four times (§9.11,
  "From the recordings"). Of the older recordings only `find-witch-hut` and `find-shrine` showed a box of these classes.
- **Played:** `gifts.window.txt` and `leaps.window.txt` (`clients/map/games/`) in a local game and, by `visits.online.window.sh`,
  over a local `h3-server`: every box, the resource bar the engine's treasury at rest after each of the seven new treasuries, the
  Prison's Knight walking, four jumps each with a walk from where the hero came out, no walk refused; every change the headless
  loop's. On day 2 the empty Wheel and Garden told; the empty Lean-to told nothing (L5's event).
- **Sounds:** the rows of these visits, `pickup%02d.82M` and `telptout.wav` in `docs/exe/sounds.toml` (§9.18).
- **Checks:** CHECKS
- **Left:** `MCL-STUB-154` to `-156`; L5's "already visited" boxes and the events the empty Corpse, Lean-to and Wagon and the
  Shrine's and Hut's refusals stand on in play; a monster's zone on any other entrance (a mine's) still cuts to the battle with
  nothing after it on the map (L4). Not recorded: a monolith's exit another hero stands on, a guarded monolith, a treasure
  chest's artifact with a full backpack.
## L2 — The computers play in a local game

*Nothing yet.*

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
