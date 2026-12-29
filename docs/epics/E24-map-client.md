# E24 — The adventure map client

Status: **refined** (2026-10-23, T0, with the user); **M1 closed** (2026-10-24, T6b: the
reviewers, the review list accepted by the user); **M2 refined** (2026-10-26, M2 T0, with the
user); **M2 closed** (2026-10-28, T6b2c: the user's hand test, the review list accepted at
T6b2a); **M3 refined** (2026-10-28, M3 T0, with the user); **M3 closed** (2026-10-31, T7c2: the
review list accepted at T7c1); **M4 refined** (2026-10-31, M4 T0, with the user); **M4 closed** (2026-11-23,
T6: six reviewers, their findings fixed or asked; the review list accepted at M5 T0); **M5
refined** (2026-11-24, M5 T0, with the user: the milestones split, M5 the hot seat on the
adventure map, M6 to M8 sketched); **M6 and M7 opened in parallel** (2026-12-04, the user: on
the sub-lanes `map-client-sub1` and `-sub2` beside the lane's M5, then M8; "The parallel plan"
below); **M6 refined** (2026-12-04, M6 T0, with the user); **M7 refined** (2026-12-04, M7 T0, with
the user); **M5 closed** (2026-12-05, T8: five hand tests on the user's machine, the review
list accepted); **M7 closed** (2026-12-23: its known differences made the original's at T9, the user's
hand test of the kit `m7d` passed); **M6 closed** (2026-12-28: its known differences made the original's at T9,
the user's hand tests of the kits `m6a` and `m6b` passed); **M8 closed** (2026-12-30: his hand tests passed, the last
questions answered). What is left: "The last task" (the sub-lane `map-client-sub1`).
Lane: map-client (`docs/lanes/map-client/HANDOFF.md`: the autonomy contract, the user's asset
notes). Opened 2026-10-23 when the user split the client lane at E17 M3's closure (CLT-Q18).
Decisions so far live here (no ADR of its own yet; ADR-0020 and ADR-0024 bind it as they bind
E17). Working detail (code readings, formats, layouts): `docs/epics/E24-design.md`, created by
the first task that has detail to record; done tasks in full: [`E24-log.md`](E24-log.md).

## Goal

The adventure map drawn with the original's own assets, truthful to the original down to the
pixel and the frame as E17's battle is: stills of a map first, then the map moving in a window,
the adventure screen around it, the engine's whole games shown, and whole games played. On E17's
foundation (the decoders `h3-assets`, the compositor `h3-render`, the SDL adapter `h3-sdl`, the
string catalogue) and its capture harness, all common paths of the two client lanes. Battles
inside a game are the battle client's (E17); this epic hands them over.

## Decisions (the user, 2026-10-23, T0; E17's binding here too)

- **E17's decisions hold** (`docs/epics/E17-clients.md`, "Decisions"): exhaustive, automated
  diffs against the original's captures (the harness under Wine, never the installation); the
  original's drawing bugs fixed and reproduced only for the comparisons (`h3_render::Bugs`); its
  redraw artifacts not copied; graphics options per effect, `faithful` the default and the only
  setting the comparisons check; asset tables per expansion, committed, identifiers and numbers
  only; loading at checkpoints, as fast as the original; every text through the string
  catalogue; **every oddity of the original an open question** (`MCL-Q<n>`, the lane HANDOFF's
  autonomy contract).
- **M1 is the map view and the screen's frame** (T0): the panels right of and below the map
  (minimap, hero and town lists, status window, resource bar, buttons) wait for M3, when the
  pieces of `h3-view` they need sit in a common crate.
- **The map moving comes before the panels** (T0): M2 the animated map in a window, M3 the
  adventure screen.
- **Test maps through `h3_map::writer`, extended by this lane** (T0): what the situations need
  and the writer lacks (rivers, a tile's pictures and flags as given, any object template) this
  lane adds to the adventure lane's writer in **additive `cross-lane` pull requests** (the
  user's consent for that kind of change, 2026-10-23), each noted in the adventure lane's inbox;
  nothing the writer writes today changes.
- **The string catalogue stays common** (T0; `clients/text/`, as T9c made it): both client
  lanes add keys.
- **A text the original sets off its centre is centred** (the user, 2026-10-31, CLT-Q28 at E17
  M5 T8c, for both client lanes: `docs/epics/E17-clients.md`, "Decisions"): in the client's
  profile the text is centred, the original's place kept for the comparisons only
  (`h3_render::Bugs`, as the cursor's x); a reading or a recording that finds such a slip fixes it
  so, with no question needed (recorded here at M3 T7c1; none found in the map client yet).
- **No freeze for loading content** (the user, 2026-12-05, at M5's closure): the window's loop
  never stops to load or decode content (a battle, its sounds, a screen) while the screen should
  move or answer; such work is done ahead of time or off the loop, and measured (the window's
  report: the frames after their time). M5 T12b's battle load at the walk's reply was one: on a
  thread of its own since M5's follow-up (design §5.56); the client lane told (its inbox).

## How the viewer sees a map (T0's finding; the types since T2: `h3_map_view::art`, `live`, *provisional*)

- **Two inputs.** The engine's import (`h3_map::import`) draws nothing and keeps no pictures: no
  terrain picture, no mirror flags, no template's DEF; it imports 5 of the 160 shipped maps
  whole, and its `ObjectView`s carry no index into the map's objects. The raw map
  (`h3_map::parse` → `RawMap`) keeps all of it: each tile's terrain, river and road with their
  pictures and flags, each template's DEF, masks and priority, each object's anchor. So the
  viewer takes the **static art** from the raw `.h3m` and the **live part** (which objects stand,
  what a random object became, the owners, the heroes, what the viewer has explored, the
  moment) from a second input. In M1 that input comes from the original's memory for the
  comparisons (`h3mem.py`, an additive harness change) or from the map's start where it needs
  no draw; the engine fills it from M4 on.
- **Random objects.** The original draws a shipped map's random objects (monsters, resources,
  artifacts, towns, dwellings) when the game starts, and the harness saw them differ from run to
  run (E17 design §6.3: the piles' amounts): a comparison on such a map reads what the original
  drew from its memory, never assumes the engine's draw (T4b: each object's template in memory,
  the copy a new game made for a random one, `E24-design.md` §2.7).
- **Where the reading starts** (`docs/exe/map.toml`): each map tile keeps a draw list of the
  objects over it; `place_object_tiles` (0x505B20) adds an entry per tile of an object's
  footprint through 0x505230, `object_tile_layers` (0x505060) gives each tile a draw layer from
  the template's masks (a flat template, the special grounds, keeps layer 0), and the objects'
  shadow pass is the encoding 3 drawer 0x47D930 (E17 design §3.3). The view (T1a's reading,
  `E24-design.md` §1): eleven passes over the whole view, tile (x, y) at (32 (x − vx),
  8 + 32 (y − vy)) clipped to (8, 8)–(600, 552), the view's top-left at adventure manager +0xE4.
  The objects (T1b's reading, `E24-design.md` §2): a 32 × 32 piece per tile of each object's
  draw list, the list ordered by its cells' layers; flat objects first, then every shadow, then
  the bodies by layer with heroes and boats as two-row objects (after layers 1 and 2), then the
  path's arrows.

## Milestones

Each milestone ends at a checkpoint with the user, after a fresh reviewer agent checked it. The
autonomy contract (lane HANDOFF) says what the agent decides alone in between. Tasks: the lane's
`QUEUE.md`, each about half a context (M6's and M7's were in their sub-lanes' queues: the user ran them beside
M5 and M8, "The parallel plan", after "The last task").

### M1 — stills of the map view (closed 2026-10-24)

Tasks T0 to T6b and the exit record: `E24-archive.md` (verbatim); the build record: `E24-log.md`; the design: `E24-design.md` §1, §2. The set of 40 captured situations (`clients/map/situations/`) is exact; a change to the viewer runs `h3map.py drawn` first (the runbook).

### M2 — the map moving (closed 2026-10-28)

Scope, decisions, tasks T1a1 to T6b2c and the exit record: `E24-archive.md` (verbatim); the build
record: `E24-log.md`; the design: `E24-design.md` §3. Its decisions that bind later milestones
(in the archive): the walk's path always the engine's (M4, M5), never a client pathfinder; M3
T0's common crate for both lanes, the key table moved into it; the edge scroll's 16 pixels
(MCL-Q6). The 13 recorded sequences (`clients/map/sequences.toml`, `timelines/`) are exact; a
change to the viewer runs `h3map.py drawn` first (it checks every timeline too).

### M3 — the adventure screen (closed 2026-10-31)

Scope, decisions, tasks T0 to T7c2 and the exit record: `E24-archive.md` (verbatim); the build
record: `E24-log.md`; the design: `E24-design.md` §4. Its decisions that bind later milestones
(in the archive): `h3-ui` the one crate both viewers share (the key table by context, both
windows' own keys the map's); the panels' live part `h3_map_view::live`'s, from the original's
memory in a recording and from the engine from M4; only the clicks that change the view work,
every other button showing its press (its dialog or the engine's action: M4, M5); the cursor
over the map from given inputs (the tile's contents, the path's reach), never computed by the
client; MCL-Q22's, Q24's and Q28's fixes the client's, the original's behind `--bugs original`
(MCL-Q14, Q15 and Q21's follow-ups: M4's). The 50 situations and the 35 sequences are exact
on the whole screen; a change to the viewer runs `h3map.py drawn` first.

### M4 — the engine's games shown (closed 2026-11-23)

Scope, decisions, tasks T0 to T6 and the exit record: `E24-archive.md` (verbatim); the build
record: `E24-log.md`; the design: `E24-design.md` §5. Its decisions that bind later milestones
(in the archive): the input through `h3-protocol`'s whole-game record (ADR-0020 point 8), never
the engine read directly; one player's view; a fact the record lacks an `MCL-Q<n>` with a note
in the engine lanes' inboxes, never a rule copied into the client; the battles hosted in the
map's window through `h3-battle-client` (the binary's dependency), the host drawing the
switch's fades. The 56 situations and every sequence and scripted game are as recorded
(`drawn`); the golden replays' records play to their end headless, and in the window with
their battles. Its review list was accepted at M5 T0 (the archive's end).

### M5 — hot seat on the adventure map (closed 2026-12-05)

Scope, decisions, tasks T0 to T13 and the exit record: `E24-archive.md` (verbatim); the build
record: `E24-log.md`; the design: `E24-design.md` §5.22 to §5.54. Its decisions that bind later
milestones (in the archive): **the engine and the server the only authority** for a client (facts
first: no rules table of the client's and no map text read in play, a fact the view lacks an
`MCL-Q<n>` with a note in the engine lanes' inboxes; the map file the pictures' source until an
ADR moves them to the server); **the shell on top** (`h3-map-client` the map's adapters, the
shell's crate calling its play, which hosts the battles through `h3-battle-client`); a computer
colour's turn ended at once until E31 (`MCL-STUB-5`); the original's random picks drawn in play
from the client's own seeded generator. A two-human hot seat on Judgement Day plays from the
shell's Begin to day 8, headless by script and in the window by hand, every command the engine's;
the hand-over, the clock's boxes and the battles' switches as recorded; five hand tests on the
user's machine (kits `m5` to `m5e`), the last two findings reproduced in the sandbox before their
fix (T13). Its review list was accepted at the closure with the user's conditions (the archive's
end); its follow-ups in the lane queue: the visit's end as `visit_and_update` draws it (done
2026-12-05, design §5.55), the battle loaded without a freeze (done 2026-12-05, design §5.56),
MCL-Q97's recording (done 2026-12-05: nothing replayed, design §5.50), MCL-Q97 (b) (the user's
change: another human's moves played after the viewer's cover; done 2026-12-05, design §5.50,
the log's "MCL-Q97 (b)").

### M6 — the hero's screens (closed 2026-12-28)

Scope, decisions, tasks T0 to T9 and the exit record: `E24-archive.md` (verbatim, its review list too); the
build record: `E24-log-m6.md`; the design: `E24-design-m6.md` (§6). Built on the sub-lane `map-client-sub1`, which
goes on with "The last task". The hero screen, the army's dialogs, the meeting (over a server on both machines), the spell book and
the casts, and the visit windows (Shipyard, market, Altar, Hill Fort, University, Tavern, the hire) are the
original's, in play every command the engine's; what
could be recorded is recorded and exact. The user's hand tests of the kits `m6a` and `m6b` passed whole; his last
decision there, the start's combination asked in the game, is built (design §6.70), and so is what the closure found, the
specialists' Upgrade away from a town (§6.71). Decisions that bind later milestones (in
the archive): a dialog both viewers show lives in `h3-ui`; what a screen shows is the engine's view or a query's
answer, never a client table; an artifact on the pointer goes back where it was picked up at every close. A change to the
viewer runs `h3map.py drawn` and the windows' sets first. Left: seven stubs, all in "The last task" below.

### M7 — the town screen (closed 2026-12-23)

Scope, decisions, tasks T0 to T9 and the exit record: `E24-archive.md` (verbatim, its review list too); the
build record: `E24-log-m7.md`; the design: `E24-design-m7.md` (§7). Built on the sub-lane `map-client-sub2`,
which ended with it. The town screen and every window of its buildings are the original's, in play every
command the engine's: 115 stills and 99 sequences exact, 31 window games, a two-human game through the
town screen to day 9; the user's hand test of the last kit, `m7d`, passed whole. Its decision that binds later
milestones (in the archive): a building's cost, a growth, a price from the engine's own `GameRuleset`, all else
from the view, the hall's offer and the events; no client table for a fact these screens show. A change to the
viewer runs `h3map.py drawn` first (it checks the town's stills and sequences too). Left: four stubs ("The last
task" below) and six entries of the review list the user has not read singly, which stand as
built until he says so (the archive's end of M7).

### M8 — live play against the server (closed 2026-12-30)

Scope, decisions, tasks T0 to T11 and the exit record: `E24-archive.md` (verbatim, its review list too); the
build record: `E24-log-m8.md`; the design: `E24-design-m8.md` (§8). Two players set a game up from the main menu
(Multiplayer, TCP/IP) over an `h3-server`, the map their host's own, and play it to its end: each seat's view live, the
others' moves as they happen and again at one's own turn, battles between two humans, the clocks, a dropped client back
on its seat, leaving, the end; saved and loaded by its host. Protocol v172. The user's hand tests of the kit `m8a` and
its followers (four looks, the last kit 7 on 2026-12-30) ended with "no more issues". **Not compared:** the network's screens
with two originals (the kit `m8-net`, 31 shots): the user agreed to do without it, they stand as read. Decisions that bind later
work (in the archive): the server the only authority for every fact, seat and choice; the map comes from the game's host and is
told as discovered; the pictures from the server; no freeze for loading content. A change to the viewer runs `h3map.py
drawn` first, one to the shell's network `h3shell.py drawn` (`net-*`, `mp-*`). Left: nine stubs ("The last task" below, L13).

### The last task — what is open of E24 and no milestone holds (the user, 2026-12-22 and 2026-12-28)

**Who:** `map-client-sub1`, in a new session. The user, 2026-12-28, 22:23: "Close M6, but this lane is the first to finish out of
the three client lanes working on this epic, so a fresh session for this lane will take on all of the open items." (It goes before
the rule of 2026-12-22, by which it would have been M7's.) Its state and how to start: `docs/lanes/map-client/sub1/HANDOFF.md`;
its tasks: `sub1/QUEUE.md`. The lane goes on with M8 beside it; what M8 leaves without a holder at its closure comes here
too. E24 closes after both. The rule for all of it: built like the original ("Faithful to the original",
`docs/08-work-process.md`): recorded and compared where it shows anything, its sounds in the ledger.

**The list below is a proposal** (M6's closing session, 2026-12-28): its cut and its order are refined with the user at the new session's
start. *Size:* small, a part of a session; medium, about one; large, several. *Needs:* "client" is this lane's crates
alone; "engine", "wire", "server" a `cross-lane` pull request with the user's consent; another lane first where it says so.
Each stub's text is in `docs/stubs.toml`, each answered question's in `docs/lanes/map-client/QUESTIONS-ANSWERED.md`.

**L1 — The visits that tell nothing:** done 2026-12-29 (`E24-log-last.md`, "L1"; design-last §9.10 to §9.18): the boxes, gains and sounds of the 17 classes, the teleporters' jump,
the marks (`MCL-STUB-23`, `-25` lifted). Left: a Seer's Hut's and a Quest Guard's boxes (`MCL-STUB-154`, L9), a guard that joins or is let go
on a teleporter's exit (`MCL-STUB-155`, L4), Space's visit in the record player (`MCL-STUB-156`, L12).

**L2 — The computers play in a local game:** done 2026-12-29 (`E24-log-last.md`, "L2"; §9.20 to §9.25): every computer and the neutrals played, fair by default, saved with
their memories; a computer's attack fought by hand, Auto or Quick (`MCL-STUB-5`, `-13` lifted). A day's turns go in the order of the colours,
where the original plays every human before the computers (its review's R-l2-1): the user keeps ours (2026-12-29).

**L3 — The right mouse button on the adventure screen:** done 2026-12-29 (`E24-log-last.md`, "L3"; §9.30 to §9.34): every tile, town, garrison, list row, the minimap, the panel
and the resource bar, a level-up's offers (`MCL-STUB-146` lifted). Left: a town list row's popup of another town (its review's R-l3-1), `MCL-STUB-160`, `-161`.

**L4 — After a battle**

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| Necromancy's raised creatures: the pickup's sound and the box (GENRLTXT 146, 147) after a won battle | none | medium | client (`CreaturesRaised` is told) | the sound ledger, 0x4AE56B ("later"); `E24-design.md` §5.19 |
| A guarded pile, scroll or artifact: what it gives and its removal after the fight | `MCL-STUB-22` | medium to large | client | M5 |
| A guarded map event's text and rewards | `MCL-STUB-14` | medium | client | M5 |
| Another human's level with one offer or none | `MCL-STUB-26` | small | client | M5 |
| A hidden battle's boxes: a beaten hero's combination, Eagle Eye's, the captured artifacts' | `MCL-STUB-125`, `CLT-STUB-22` | medium | client | M6; `sub1/QUEUE.md`'s inbox, 2026-12-28 (#1834) |
| A draw against another player's hero, on the map | `MCL-STUB-12` | small | a recording first (Wine) | M5 |

**L5 — What the engine must tell:** done 2026-12-29 (`E24-log-last.md`, "L5"; §9.50 to §9.58): the week's and the month's names, the refusals, the marks, the exact monsters, the
cursor's defended towns, a map's biographies, a random artifact's picture (`MCL-STUB-1`, `-102`, `-216`, `SRV-STUB-4`, `-10` lifted; the town list is the town
lane's, TWN-LST-001). Left: an artifact the map places told as none (its review's R-l5-1), a School or a Cartographer too dear (`MCL-STUB-166`).

**L6 — A computer's turn as the original shows it** (after L2; one protocol version)

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| `ai_hero_turn` 0x5261F0 and its callers read for what they show | none | medium | a reading | M4's review item 6 |
| An enemy hero steps out of the fog and back into it | MCL-Q44 (a) | medium | engine, wire; ADR-0016 point 6 amended (`shared/`) | M4 |
| The hourglass fills by the heroes' movement: the glass's level told alone, no numbers | MCL-Q43 (a) | small | engine, server | M4 |
| The view goes to each of a computer's heroes in sight, one that stands still too | MCL-Q45 (a) | medium | engine, wire | M4 |
| A computer's hero taking something beside him: view, turn, fading, sound | MCL-Q46 (a) | medium | engine, wire | M4 |
| A computer's hero beaten by another computer's in sight dissolves | `MCL-STUB-88` | small | client, with the above | M8; design-m8 §8.54 |
| Each computer's crest in turn on the panel while the computers think | `MCL-STUB-224` | small | client, with the above | M7; design-m7 §7.107 |

**L7 — A click or a key stops a walk:** done 2026-12-29 (`E24-log-last.md`, "L7"; §9.70 to §9.76): a walk taken step by step, over a server on its clock (`MCL-STUB-24` lifted).
Left: a walk's pace is not in the server's journal (a restored game's goes on at 150 ms a step).

**L8 to L10 — The adventure options, the quest log, the Kingdom Overview** (the notices of `MCL-STUB-7`): done 2026-12-29 (`E24-log-last.md`; §9.80 to §9.105):

- **L8:** the adventure options, the dig, Replay Opponent Turn, the puzzle map (`MCL-STUB-121`, `TWN-STUB-26` lifted). Left: the scenario information (`MCL-STUB-175`).
- **L9:** the quest log from the panel, the hero screen and the meeting, an ally's too (`MCL-STUB-103`, `-220` lifted). Left: the huts' boxes (`MCL-STUB-154`); over an
  ally's screen one's own hero's Quest Log shows the ally's quests (its review's R-l9-1).
- **L10:** the Kingdom Overview, its review's findings mended. Left: nothing known.

**L11 — Sounds and small ones**

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| Each battle draws one of 8 opening sounds and one of 4 tracks | MCL-Q96 (a) | small | client, the client lane's crate | M5 |
| Enter on the map moves the view | MCL-Q108 (a) | small | a reading first (`adventure_key_down` 0x408C40) | M8 |
| A hero's walking pose at a hot seat's turn start and after unseen moves | MCL-Q82 | small | a reading first (0x4CCAB4) | M5 |
| A music track begins at once (ours after its decoding, about 180 ms) | none | small to medium | client (`audio.rs`) | M2's list |
| The last track asked for again at a visit's end | none | small | client | the sound ledger, 0x4AAB70 (`missing`, this lane's only one) |
| A step on a road sounds as the terrain's `HORSE2x`: an option, asked of the user first | MCL-Q11 (c) | small | client | `sub1/QUEUE.md`'s inbox, 2026-11-27 |
| The minimap's drag feels slow to the user: measured against the original's | none | small | client | `sub1/QUEUE.md`'s inbox, 2026-12-16, (1); the kit `m7a` |
| A Host the server refuses ends without a word: a box in the client's words | none | small | client, the client lane's crate | `sub1/QUEUE.md`'s inbox, 2026-12-22 (E22's try, (1)) |
| The arrows of a hero a Castle Gate sent | `MCL-STUB-212` | small | client | M7; design-m7 §7.98 |
| An ally's human's hero visited by a town event's building | `MCL-STUB-219` | small | client's host | M7; design-m7 §7.95 |
| Another human's turn in a server's game: the line over the crest and his name under it | `MCL-STUB-223` | small | client | M7; design-m7 §7.107 |
| A computer ally's requests for resources | `MCL-STUB-152` | small | the ai lane's event first (its inbox); then a `Fact` of `h3_map_view::ending` | `E24-design-m6.md` §6.60 |
| A map battle's obstacles are the tile's own, never the dice: *the engine's half done 2026-12-28* (BAT-GEO-004, GAM-BAT-001); left, the battle sequences' drawn frames (`clients/map/timelines/drawn.txt`) with the archives | MCL-Q49 (a) | small | `docs/formats/installation.md` §7.66; the lane's inbox, 2026-12-28 | M4 |

**L12 — Records, and what was never recorded**

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| A chest's box with both amounts in a replayed record | MCL-Q41 (a) | small | client | M4 |
| Auto Combat enabled when a computer attacks, in the recorded games | MCL-Q83 (a) | small | server (`h3-server record` keeps a scripted player a computer) | M5 |
| A record's days left and last warning; a declined guards' question; a hot seat's defended battle | `MCL-STUB-4`, `-15`, `-16` | medium | client; `-15` the wire | M4, M5 |
| An object added in play, in a record drawn on its map's file (the test tooling's alone) | `MCL-STUB-70` | small | client | M8 |
| Town Portal to an ally's town, Dimension Door from a boat | none | small | recordings (Wine) | M6's list, 28 |
| Whether `map_timed_events` 0x4CD910 holds a negative amount at 0 | MCL-Q86 | small | a reading | M5 |

**Not on the list:** *slips of the original, not built (the user, 2026-12-22):* the empty box of a map's timed event with neither text nor
resources. *Nothing to build:* `MCL-STUB-71` (no such object is known), the map's track after a battle (MCL-Q78). *M8's:* L13,
below. *Done of the answered twenty* (2026-12-23, design-m8 §8.62):
MCL-Q37 (a)'s days, MCL-Q39, Q88, Q92; *of M5's stubs* (2026-12-28, design-m7 §7.106) `MCL-STUB-20` and `-21`. *M7's review
list* (`E24-archive.md`, "M7's closure additions") waits for nothing: of its last six entries 3 and 5 are built, 4 explained, and
the user did not object to 1, 2 and 6 (2026-12-23).

**L13 — What M8 leaves** (its closure, 2026-12-30; no task holds these yet: their cut with the user, the sizes
estimates. L11's row of a refused Host is built,
MCL-Q127 (b), design-m8 §8.71)

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| The transfer's dialog in the middle of the loading screen (a network game's start, load and join); a guest's true share | `MCL-STUB-54` | small to medium | client; the share a field of `GameJoined` (wire) | design-m8 §8.71 |
| Random Map in a network game | `MCL-STUB-50` | large | client, wire, server (E14's generator) | design-m8 §8.47 |
| A local save hosted over the network | `MCL-STUB-97` | medium | client, server (its P7) | design-m8 §8.63 |
| A town's own window open as a server's view opens (a client started again, a restart) | `MCL-STUB-93` | medium | client | design-m8 §8.57 |
| The hero in an ally's garrison, his town opened from afar | `MCL-STUB-86` | small | wire (`AllyHeroView` told to whoever may open the town) | design-m8 §8.57 |
| A network game's destinations kept over a client's restart | `MCL-STUB-89` | small | client (`seats.toml`) | design-m8 §8.62 |
| The chat: a single game's cheat codes, the line's width check, wrapped lines counted | `MCL-STUB-36` | small | client; the cheats E09 T73's | design-m8 §8.30, §8.55 |
| A hot seat's hidden battle's question in its record | `MCL-STUB-40` | small | client | design-m8 §8.39 |

The shell's clips without the window's focus (`MCL-STUB-83`) are the client lane's (its queue). *On no stub:* a command that is no walk (a purchase, an
answer) still holds the window for its round trip to the server (design-m8 §8.19, M8's review list, 21: unnoticed on one PC, felt from
about 100 ms: before play over the internet); no page to edit the server's address; a client that takes its seat up inside a battle cannot name it, so the clock waits its 15 s; the server's
`void/` without a bound (the server lane's queue).

### The parallel plan (the user, 2026-12-04)

M5's rest and M6 to M8 split along the seam between the hero's screens, the town screen and the
transport, on three agents at once (`docs/08-work-process.md`, "Sub-lanes"); the lane HANDOFF
holds the id ranges. The user's plan; the points after the first the agent's, *provisional*, each
confirmed at the milestones' T0s.

- **Who:** the lane M5 (closed 2026-12-05), then M8; `map-client-sub1`
  M6 (closed 2026-12-28), then "The last task"; `map-client-sub2` M7 (closed 2026-12-23, the sub-lane ended). Each milestone begins with its
  T0 with the user, as M5 did.
- **The dialogs both screens show have one owner, M6's** (confirmed by the user at M6 T0). The original shows the same dialog
  from a map's object and from a town: the recruit dialog (a dwelling's hire, the town's
  recruitment), the market (a Trading Post, the Marketplace), the Shipyard, the Tavern (a map
  Tavern's, the town's), the creature dialog (its Upgrade in a town: the town lane's E09 T70
  note) and the army's exchange and split (the meeting's, the town's garrison and visitor bars),
  the spell book, the hero screen opened from a town. M6 builds them; M7 builds the town's own
  parts first (the town's view, the hall and its builds, the fort, the Mage Guild, the windows of
  the buildings only a town has) and hosts M6's once merged. A shared dialog M7 needs before M6
  has it is asked of the user, never built twice.
- **Where the agents meet:** each screen in modules of its own, joined to play at one place (the
  notices of `MCL-STUB-7` narrowed per screen); `h3_map_view::timeline`, `notice` and
  `h3_map_client`'s `play`, `hot_seat`, `window` and `paint` are what all three change: merge
  `master` before each push.
- **The session underneath:** M6's and M7's screens send their commands and take their facts
  through play's session (`h3_map_client::hot_seat`), never around it; M8's first build task puts
  the seam for the server under that session with no behaviour changed.
- **The user's checks:** a kit and its notes named by milestone (`m6a`, `m7a`, …) in the user's
  `clients/out/win/`, so that hand tests of different milestones do not mix; the README's E24 row
  updated by whichever agent closes a milestone, in its `shared/` pull request.

### Later (refined when they come)

- **A computer's turn as the original shows it** (M4's review item 6, accepted at M5 T0):
  `ai_hero_turn` and its callers read once E31 gives the computers turns.
- A spectator's view of a game (M4 T0); a loaded saved game's draw lists, if a comparison needs
  one (M1 T6b); shipped maps with towns once E09 builds them.
- HD layouts, graphics options beyond `faithful`, video.

## Research items from the asset notes

| Item | Where |
|---|---|
| 9. The adventure map's object draw order (the user: neither they nor VCMI got it exactly right); the objects' shadows | **Closed** (T4b): M1 T1b (read, `E24-design.md` §2), T4a (its frames, §2.6), T4b (random objects, shipped maps' views, §2.7); heroes and boats among the layers since T5a (§2.8) |
| 3. Licences of MMArchive and homm3-unpacker before reading their code | stop the line: a question first, when a task wants them |
| 4. The video archives | later |
| 7. The HD patch as a source of fixes and for HD | later |

## Risks and known gaps

- **The original's moment.** A still is exact only at a known game time: whether the harness's
  virtual clock (`xdd.dll`) drives the adventure map's animations and colour cycles as it drives
  the battle's (T3b2: it does); the palette step is read from memory, the menus run in real time.
- **Random objects drawn in real time** (above): the comparisons depend on reading them from the
  original's memory.
- **The engine lags the viewer:** a record lacks facts the original shows (M4's MCL-Q36 to Q55:
  a hero coming into sight, a mine's production, a Box's untold rewards, the days without a
  town), each built plainly meanwhile and asked of the engine lanes; the towns' screens (E09) and
  the end of a game (E10) come with their epics.
- **The engine's games against the original** (M4): only what no random draw separates compares
  frame by frame (scripted commands on maps without random objects between them); a computer
  player's moves cannot be scripted in the original, so its turn is compared by what the viewer
  sees of it, not by its choices.
- **M5 rests on other lanes:** the shell's own crate (the client lane), a loaded game's humans
  (the adventure lane), the facts the view lacks (the adventure and server lanes); T2 builds
  `h3-map-client` first so the shell's move has a target, and each gap is built plainly
  meanwhile.
- **The writer belongs to another lane:** each addition is a `cross-lane` pull request; a
  situation waits for its merge.
- **Wine is not Windows** (E17's risk): a difference only Wine could cause needs a check on
  Windows.
- **The map's input without the engine** (M2): a direction key steps the hero through obstacles
  (the original's `hero_step_allowed` is the engine's rules, M5), a click shows only a path a
  recording or a situation gave (the engine's paths: M4, M5), and no step costs points (the
  walk on after a held key's release has no end but the queue's: MCL-Q10). In play since M5 T4a
  the engine's: its reach, its walks, its refusals.
- **The facts the view lacks in play** (T4's list, begun at T4a, completed at T4c by the facts
  audit: design §5.29): every fact play shows comes from the record, the decision or `observe`
  (MCL-Q60, `SRV-STUB-5`) but these, each asked of the engine lanes (their inboxes told): a
  hero's name and portrait (MCL-Q61), the map's texts (MCL-Q62; Pandora's Box's still read from
  the map file meanwhile), a monster's exact count (MCL-Q63), the teams (MCL-Q64), the derived
  values (MCL-Q65, with MCL-Q36: the artifacts' skills, Leadership, Luck), a level-up offer's
  level (MCL-Q66), an unnamed town's name (MCL-Q67, the client's seeded pick meanwhile), a
  join's slot (MCL-Q69); the selected hero's costs past today and the tiles a monster guards
  (MCL-Q37), a step's own points and reveal (MCL-Q39); a once-per-hero mark (`SRV-STUB-4`),
  where an added artifact lands (`SRV-STUB-7`), a mine's income (`SRV-STUB-10`). Taken from the
  record at T4c: the Warrior's Tomb's morale, a Cartographer's price and tiles, the
  observatories' visit, the Deity's week, a reply's object taken, the slots where told, a
  creature's number (the packs' handle, `engine::Creatures`). An unasked decision (a hire, a
  Shipyard, a visit window, a meeting, an army dialog) is closed by its notice (`MCL-STUB-7`)
  until M6 and M7 build it (a monster's offer played since T6a, the guards' questions asked since
  T6e1).

## Review lists

M1's review lists (three reviewers, T6b; the list accepted), M2's (accepted at T6b2a), M3's
(six reviewers at T7, the list accepted at T7c1) and M4's (six reviewers at T6, the list
accepted at M5 T0 with the user's six answers), M5's (accepted at its closure, T8, with its
additions T9 to T12), M6's (read with the user at T8, its known differences built at T9) M7's (the same; six
entries stand as built until he says so) and M8's (read with the user from 2026-12-22 on, its known differences built at T10, its
last nine questions answered 2026-12-30): `E24-archive.md`. Later milestones add theirs here.
