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
- **The session** (protocol v171, v169 before the merge of L5 and L9): the puzzle's pictures of every tile an uncovered
  piece touches (`touches`, harvested), a frame of the map's edge for one off the map (MCL-Q557); the scenery told by the
  cells its picture draws (`h3_map::pictures`' table, `clients/capture/h3cells.py`; `TWN-STUB-26` lifted, for the regular
  view too).

**Recorded** (`h3map.py screens`, `clients/map/screens/set.toml`): 24 screens under Wine, each twice, all as recorded
(kept parts and `drawn.txt` committed): the options opened, hinted, held, helped and closed; the puzzle covered, with one,
six and all Obelisks, two steps of its dissolve, OK held, closed, in the map's two corners, and the pieces of all nine
factions. 16 of them without a differing pixel; the other eight with the 2 to 7 pixels no piece of their faction covers
(Castle, Tower, Dungeon, Fortress), where the original shows the map before a piece is gone and ours is told nothing
(MCL-Q557). `world --drawn` unchanged. Not recorded: the dig and its boxes (the message box and its pictures are recorded
elsewhere; played), Replay Opponent Turn (its walks are M8 T11's; the original's needs a second player's turn before each
capture; read and played).

What the recordings corrected in the reading: the view's columns lie from the screen's left edge, not from the rectangle's;
the window's items are drawn again after the dissolve; the default cursor's frame 1 shows over an item of the options.

**Played:** `clients/map/games/options.window.txt` (hot seat: the options by button and key, the dig refused and done, the
puzzle, Obelisks' visits), `world.window.txt` (the puzzle over the view of the world), `options.online.window.sh` (two
clients of a server; on the other's turn Dig and Replay disabled, the puzzle opens): every change of each window drawn again
headless without a difference, before the merge and after it (then with the server's debug build of v171, which the script
runs: an older one is refused as `Protocol`).

**Sounds:** six call sites' rows built (0x40EF1E, 0x40F000, 0x40F0C7 the dig's, 0x41A874 the puzzle's, 0x41AA69 and 0x5FCB55
the terrain's track after it); `sounds --check` covers all 156.

**Checks** (the last code commit `76966ee1c`, the merge of `map-client/e24-last` with L1's net, L5's first and L9): GitHub's
`clients.yml` run 52472905306 and `ci.yml` run 52472904567 green (fmt, clippy, every test, 100 % coverage, `check-docs`,
`check-stubs`, `check-exe-map`). Locally: `exe.py check` and `cited` (12,902 addresses, none uncovered), `sounds --check`,
`h3cells.py` as the archives have them, the harness's tests but one that failed before L8 too (`test_h3altar`: it expects
35 recordings of a set of 38).

**Left:** the scenario information in play (`MCL-STUB-175`: a notice; the shell's panel wants an in-play mode with the
players' rows, lent through `play::Dialogs`, in a campaign's game the campaign's screen); an object that reaches into the
view with cells that draw nothing is not told, so that it cannot shape the order of the others there as in the original
(as MCL-Q99 for the regular view; none in the recordings). Questions MCL-Q556 (when Replay is enabled) and MCL-Q557, both answered (a) by the user, 2026-12-29.

### L8b — The review's findings, and the scenario information in play

2026-12-29, `map-client/e24-last-l8b`, `cross-lane` (the engine's and the wire's parts the town and server lanes', the
screen the client lane's: consented). Design: `E24-design-last.md` §9.84 to §9.87.

**The review** (R-l8-1 to -8, no must-fix):
- **R-l8-1, Replay after a load:** the original's save keeps the others' turn records (0x49DC60, 0x49DAC0). A loaded game's
  re-run now tells its players from the last round on as it told them then (`GameSession::restored_told`; a server's restarted
  or loaded game `reopened_told`), and the view shows those turns from a loop of their own (`others_play`,
  `Screen::Replay`); a loaded hot seat's next human begins with all it missed.
- **R-l8-2, -3:** `docs/06-security.md` and MCL-Q557 say all the puzzle tells: whole objects beside the opened tiles too. The
  same sentence of ADR-0016 goes to `master` by the lead.
- **R-l8-4:** `DrawLists::without` and the gate's count of what an unseen object orders (MCL-Q558, §9.85).
- **R-l8-5 to -8:** the fog counts for Replay; a world view closed by the turn's end under its puzzle map tells the map's loop,
  so its music comes back; a key file that binds P to another command goes on working, the client's own binding giving way
  with a line in the report (`Keys::yielded`); an object told far past the puzzle's view is refused before its map is made.

**The scenario information** (`MCL-STUB-175` lifted; `MCL-STUB-176` the campaign's own screen, which nothing reaches before
E18):
- **Read whole:** 0x567290, its rows 0x5693A0, its flags 0x5698C0, its procedure 0x5699C0, the victory's and the loss's
  words 0x5139E0, 0x513800.
- **The engine** (GAM-SCN-001, `h3_game::scenario`): each player's faction and first hero as begun (kept from the build, not
  hashed), the towns and the monster the conditions name. **The wire:** v172, `GameQuery::Scenario` with the map's header.
- **The client:** `h3_view::shell::scenario`'s in-play mode (`informing`), its facts and words
  (`h3_map_view::scenario_information`), lent by the shell as Save's screen (`Dialogs::information`).
- @@RECORDED@@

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
