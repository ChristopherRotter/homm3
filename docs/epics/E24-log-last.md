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

2026-12-28 to -29, `map-client/e24-last-l8`, `cross-lane` (the user's consent of L0): the engine's and the wire's parts the
town lane's. Design: `E24-design-last.md` §9.80 to §9.84.

**Read** (`docs/exe/map.toml`): the Adventure Options dialog whole (0x4051D0, 0x405690, 0x4056C0, 0x405730) and what runs it
(0x41AB00); the puzzle map (0x41A7F0, its dialog 0x52C1E0, 0x52C5A0, 0x52C640, the pieces 0x52C6C0); the dig from the map's
side (`hero_dig` 0x40EC90); Replay Opponent Turn (0x49D7A0, 0x49DA70); the scenario information (0x513740, 0x567290). What
was there: the engine's dig, Obelisks and puzzle projection (E09 T77 to T82), the shell's scenario panel (E27 M3) but no
in-play mode of it, M8 T11's walks shown again.

**Built:**
- **The window** (`h3_map_view::adventure_options`, play's `options_play`): the five buttons and OK, their keys, hints, help
  and cursor, each enabled as the original's; A and the button open it, its choice then runs. P, I and D run three of them
  on the map without the window (new commands of the key table).
- **The dig:** asked of the host (`DigAsked`), its texts, its hole, the Grail taken or not, its sounds (`[dig]`); a refusal
  tells what the original tells.
- **The puzzle map** (`h3_map_view::puzzle`, `scene::puzzled`, `puzzle_play`): from the options, P, the view of the world's
  button (`MCL-STUB-121` lifted) and an Obelisk's first visit by the team; the dissolve, the grey, the pieces of every
  faction. Never the view's place, never the Grail's mark (decision 284).
- **Replay Opponent Turn** on M8 T11's `timeline/missed.rs`: the map as the others' turns found it kept for the whole turn,
  in a single game's view too.
- **The session** (protocol v169): the puzzle's pictures of every tile an uncovered piece touches (`touches`, harvested), a
  frame of the map's edge for one off the map (MCL-Q557); the scenery told by the cells its picture draws
  (`h3_map::pictures`' table, `clients/capture/h3cells.py`; `TWN-STUB-26` lifted, for the regular view too).

**Recorded** (`h3map.py screens`, `clients/map/screens/set.toml`): @RECORDED@

What the recordings corrected in the reading: the view's columns lie from the screen's left edge, not from the rectangle's;
the window's items are drawn again after the dissolve; the default cursor's frame 1 shows over an item of the options.

**Played:** `clients/map/games/options.window.txt` (hot seat: the options by button and key, the dig refused and done, the
puzzle, Obelisks' visits), `world.window.txt` (the puzzle over the view of the world), `options.online.window.sh` (two
clients of a server; on the other's turn Dig and Replay disabled, the puzzle opens): every change of each window drawn again
headless without a difference. @PLAYED@

**Sounds:** six call sites' rows built (0x40EF1E, 0x40F000, 0x40F0C7 the dig's, 0x41A874 the puzzle's, 0x41AA69 and 0x5FCB55
the terrain's track after it); `sounds --check` covers all 156.

**Checks:** @CHECKS@

**Left:** the scenario information in play (`MCL-STUB-175`: a notice; the shell's panel wants an in-play mode with the
players' rows, lent through `play::Dialogs`, in a campaign's game the campaign's screen); an object that reaches into the
view with cells that draw nothing is not told, so that it cannot shape the order of the others there as in the original
(as MCL-Q99 for the regular view; none in the recordings). Questions MCL-Q556 (when Replay is enabled) and MCL-Q557.

## L9 — The quest log

*Nothing yet.*

## L10 — The Kingdom Overview

*Nothing yet.*

## L11 — Sounds and small ones

*Nothing yet.*

## L12 — Records, and what was never recorded

*Nothing yet.*
