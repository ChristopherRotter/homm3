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
the user's hand tests of the kits `m6a` and `m6b` passed); the next task in the lane's `QUEUE.md`.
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

### M8 — live play against the server (refined 2026-12-05, M8 T0, with the user)

A whole game played on an `h3-server` by map clients, a human seat each, over E16's whole-game
wire (M5 to M7), set up through the original's Multiplayer → TCP/IP path.

- **Scope:** the game set up from the shell (TCP/IP's stage 2 against a server, the scenario
  screen as a network host or guest, Begin), the host's map transferred to the server at the
  start and revealed to each player as discovered; each seat's view live (the other players'
  moves in its sight as they happen), its battles over the wire, the server's turn clock, a
  dropped client's re-join, leaving seats and the game's end. Humans only (the server has no
  computer players on the map yet: E16's "What M5 left out"); accounts, ladders, the server
  browser and ranked play stay E28's.
- **Decisions (the user, M8 T0, 2026-12-05):**
  - **The entry: the original's TCP/IP path against a server** (the survey: design §8.1).
    Search asks the server's address, the rows list its whole games, Join takes a seat, Host
    opens the scenario screen as a network host: the single and hot-seat one (E27) re-applied, the
    guests' choices relayed through the server; Begin starts the game. A command line first (the
    tests, the kits). The shell's parts (`CLT-STUB-6`, the scenario screen) are the client lane's
    code: built by this lane in `cross-lane` pull requests, the client lane told.
  - **The map comes from the game's host:** its client provides the map (a file of its own, or a
    random map its local configuration generates: the original's generator, E14, or the
    project's, E30), transferred to the server at the game's start, saved there and distributed
    to the players as they discover it: the only way custom scenarios play through a server. The
    server's map offers stay (tests, ranked play).
  - **The pictures from the server first** (supersedes M5 T0's "the pictures later"): an ADR
    amending ADR-0020 point 8, with the server's acceptance of a host's map, before play over the
    wire; the import keeps the map's pictures, the wire reveals them as discovered, the view is
    built from them, the hot seat's too; the recordings keep their files (test tooling).
  - **The wire's gaps closed by this lane** in `cross-lane` pull requests, the user's consent per
    pull request (as M5 T11b2's `HeroSighted`): the decision views a seat's dialogs need
    (`SRV-STUB-5`), a hero's facts (`MCL-STUB-100`), and whatever else play reads from the engine
    in-process (T1's list).
  - **Other players' moves** are shown in each view's sight as they happen (the other-turn panel,
    Enemy speed), as a computer's are; in a hot seat after the viewer's cover (MCL-Q97 (b), the
    user 2026-12-05, built before T1 as M5's follow-up).
  - M5's rules hold: the engine and the server the only authority, the shell on top, no freeze
    for loading content.
- **Exit:** two map clients on one local `h3-server` play Judgement Day (humans only) from the
  game's creation to day 8: headless by script, and in the window by hand on the user's PC (kit
  `m8a`); each sees the other's moves in its sight live, the server's turn clock runs, a dropped
  client re-joins by its token, the battles (two humans' among them) run over the wire.
- **Tasks** (each cut with the user at its start; the queue holds the next in full): T1 the
  session's seam, no behaviour changed (a host's duties apart from a seat's reads; every
  in-process read of the engine's state listed); T2 the map from the host and its pictures from
  the server (the ADR draft for the user's acceptance, then the `cross-lane` builds: the import,
  the wire, the server's upload, the view); T3 the wire's gaps (`cross-lane`; the objects' own
  texts and guards among them since T2b3c, MCL-Q62 (a), Q84 (a)); T4 a headless
  client of a whole game (dial, create with the host's map or join, the content check, play by
  script, re-join, the seat's record); T5 the window's live play (the view fed from the
  connection, the others' moves live, the server's clock); T6 battles over the wire (a seat's,
  two humans'); T7 the entry (Host, Join, Search and the network scenario screen read and recorded
  under Wine, then built against the server; may become a milestone of its own at its start); T8
  drops, leaving seats, the game's end; T9 M8's closure (the reviewers, the review list, the kit
  `m8a`, a hand test). Done tasks in full: [`E24-log-m8.md`](E24-log-m8.md); the design:
  [`E24-design-m8.md`](E24-design-m8.md) (§8). **T0 to T5 done** 2026-12-05 to 2026-12-15 (their
  lines moved verbatim to [`E24-archive.md`](E24-archive.md), "M8's done tasks"; each task's
  record in the log's "M8 T…"). **T6** to **T9** as they stood on 2026-12-22 are there too; a line each:
  - **T6 done** 2026-12-17: battles over the wire: a seat's, a defended one, two humans', a level-up's
    own time, Auto Combat and Quick Combat (design-m8 §8.35 to §8.39; protocol v148).
  - **T7 done** 2026-12-22, the entry: **T7a** the original's read (§8.40), **T7b** the server's setup phase and
    the client's link (§8.41 to §8.45; v150 to v152), **T7c** the shell's stage 2 (§8.46), **T7d** the
    network scenario screen (§8.47), **T7e** Begin into play and the shell's `--online` (§8.48); MCL-Q113
    to Q117 answered, Q126, Q128, Q131 and Q140 too (2026-12-22), Q122 to Q125, Q127 and Q130 open;
    `CLT-STUB-6` narrowed.
  - **T8 done** 2026-12-22, drops, leaving seats and the end (the original's §8.49, the cases §8.50): **T8a**
    the session under play, **T8b** leaving, the eliminations and the ends, its step b7 on the server
    (v157); MCL-Q148 to Q151 answered by the user (2026-12-22, as built), Q146, Q147, Q152, Q171,
    Q172 and Q177 too (the same day); Q174 open.
  - **T9 in progress**, the closure: seven reviewers and their findings' fixes **done** 2026-12-22
    (§8.51; R4-4 with M6's closure, T8 there, 2026-12-22); the hand test of the kit `m8a` **played to its end**
    2026-12-22, its findings fixed (§8.52 to §8.55). **Left:** the user's second look, the kit `m8-net`, his answers,
    M8's archive.
  - **T10 done** 2026-12-23, the known differences made the original's (19 items; §8.55 to §8.60; protocol v163).
  - **The second look** (the user, 2026-12-23): its seven points built the same day: six in §8.29, §8.53, §8.54 and §8.62,
    Load Game over the network in §8.63 (protocol v168). **T11 done** 2026-12-24 (MCL-Q336, §8.64).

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

**L1 — The visits that tell nothing** (the user met it in his hand test of the packaged client, 2026-12-28)

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| The boxes and the gains of 17 classes of objects (a Water Wheel, a Campfire, a Sea Chest, a Scholar, a Shrine, a Witch Hut, …): no box in play, the resource bar too low until the next turn or a town screen's close | none | large | client | `sub1/QUEUE.md`, L1: the table, the reasons, the proposal (a63b8c557) |
| The mouse-over's visited marks: an asked object's, a Keymaster's Tent's, one a battle drops | `MCL-STUB-23` | medium | client | M5 |
| A mine's sound at a revisit after its guards are beaten | `MCL-STUB-25` | small | client | M5 |

**L2 — The computers play in a local game** (today every computer's turn is ended at once: a single game has idle opponents)

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| The computers' turns hosted: `h3_sim::computer::Host` in `h3_map_client::host`, fair by default, the faithful one an option; its memory in the save; the unowned battle sides by the same host | `MCL-STUB-5` | large | client; the save is the client lane's (`h3-client`'s `save.rs`; its `CLT-S2` waits for this) | `sub1/QUEUE.md`'s inbox, 2026-12-08 and 2026-12-22 (E31 T5c, T7e) |
| A computer's attack on a human in play's window | `MCL-STUB-13` | medium | client, with the above | M5; `E24-design.md` §5.34 |
| The computers' music, its fall and return at a new day | `MCL-STUB-5` | small | client, with the above | `E24-design.md` §5.48 |

**L3 — The right mouse button on the adventure screen** (the audit's largest gap)

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| Every other tile's text (`object_popup_text` 0x4137C0, not read whole), a town's popup, a garrison's, the hero and town lists' rows, the minimap's, the panel's and the resource bar's help; a monster's and a hero's are built (`E24-design-m6.md` §6.58) | `MCL-STUB-146` | large, in steps | client; much is on the wire (v54, v144, v146) | M3's list; `E24-design.md` §4.14, §4.15; the hand test of `m7b` |
| A level-up's offer: the right press holds the skill's description | none | small | client | M4's list; `levels.rs`; `E24-design.md` §5.5 |

**L4 — After a battle**

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| Necromancy's raised creatures: the pickup's sound and the box (GENRLTXT 146, 147) after a won battle | none | medium | client (`CreaturesRaised` is told) | the sound ledger, 0x4AE56B ("later"); `E24-design.md` §5.19 |
| A guarded pile, scroll or artifact: what it gives and its removal after the fight | `MCL-STUB-22` | medium to large | client | M5 |
| A guarded map event's text and rewards | `MCL-STUB-14` | medium | client | M5 |
| Another human's level with one offer or none | `MCL-STUB-26` | small | client | M5 |
| A hidden battle's boxes: a beaten hero's combination, Eagle Eye's, the captured artifacts' | `MCL-STUB-125`, `CLT-STUB-22` | medium | client | M6; `sub1/QUEUE.md`'s inbox, 2026-12-28 (#1834) |
| A draw against another player's hero, on the map | `MCL-STUB-12` | small | a recording first (Wine) | M5 |

**L5 — What the engine must tell: texts and lists** (one `cross-lane` pull request, one protocol version)

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| "Already visited" at a once-per-hero object; the Library's refusal of a low level | MCL-Q42 (a) | small | engine, wire | M4 |
| An ordinary week's and month's name drawn at random, the same for all players | MCL-Q40 (a) | small | engine, wire | M4 |
| The exact number of monsters that ask gold to join | MCL-Q63 (a) | small | engine, wire | M5 |
| A freed abandoned mine's real resource | MCL-Q48 (a) | small | engine, wire | M4 |
| The cursor's swords over a defended town or garrison; a visited bank's guards in its hint | MCL-Q37 (a), the rest | medium | engine, wire | M4 |
| A map author's biography of a hero | `MCL-STUB-102` | small | engine, wire | M6 |
| A record's random artifact drawn as what it became | `MCL-STUB-1` | small | engine, wire | M4 |
| *Done 2026-12-28 by the town lane, the client's half too (TWN-LST-001, protocol v169):* a town taken later stands last in the town list | `MCL-STUB-216`, lifted | – | – | M7; design-m7 §7.92 |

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

**L7 — A click or a key stops a walk**

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| The walk one command, its steps streamed, the rest cancelled after the current step | MCL-Q87 (b), `MCL-STUB-24` | large | server and client; the engine's half is built (`AdventureCommand::Walk`, F5, ADR-0017 point 13) | M5's hand test |

**L8 to L10 — The adventure options, the quest log, the Kingdom Overview** (the notices of `MCL-STUB-7`; each a screen to read, record and build;
their facts are on the wire)

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| **L8** The adventure options with the dig, and the puzzle map; the view of the world's puzzle button | `MCL-STUB-7`, `-121` | large | client (`GameQuery::Puzzle`) | `sub1/QUEUE.md`'s inbox, 2026-12-05 (E09 T74); `map.toml` 0x4051D0, 0x41AB00, 0x41A7F0 |
| **L9** The quest log, from the panel, the hero screen and the meeting | `MCL-STUB-7`, `-103` | large | client (the view's `quests`) | `map.toml`, `quest_log_open` 0x52E430 |
| **L9** An ally's quests from its garrison hero's screen | `MCL-STUB-220` (MCL-Q331 (b)) | small | engine, wire, the security doc | M7; `sub1/QUEUE.md`'s inbox, 2026-12-23 |
| **L10** The Kingdom Overview; its heroes page offers the specialists' Upgrade (`creature::specialty`) | `MCL-STUB-7` | large | client | `map.toml` 0x51E8D0, 0x51BD50, 0x51EE50; `E24-design-m6.md` §6.71 |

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
resources. *Nothing to build:* `MCL-STUB-71` (no such object is known), the map's track after a battle (MCL-Q78). *M8's, while it is
open:* `MCL-STUB-36`, `-40`, `-50`, `-54`, `-83`, `-85`, `-86`, `-89`, `-90`, `-93`, `-97`. *Done of the answered twenty* (2026-12-23, design-m8 §8.62):
MCL-Q37 (a)'s days, MCL-Q39, Q88, Q92; *of M5's stubs* (2026-12-28, design-m7 §7.106) `MCL-STUB-20` and `-21`. *M7's review
list* (`E24-archive.md`, "M7's closure additions") waits for nothing: of its last six entries 3 and 5 are built, 4 explained, and
the user did not object to 1, 2 and 6 (2026-12-23).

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
additions T9 to T12), M6's (read with the user at T8, its known differences built at T9) and M7's (the same; six
entries stand as built until he says so): `E24-archive.md`. Later milestones add theirs here.

**M8's** (queued for its closure, T9; the seven reviewers' list of 2026-12-22 without what their
fixes and the user's answers settled, with the choices of T7b3 to T8b). Each item: what a player
or an operator meets, the original's, what was chosen (*provisional*), the recommendation.
**[LOOK]** marks the ten to read; the others are recommended as they are unless they say more.
**Of the questions named below** the user answered MCL-Q95, Q96, Q100, Q105, Q108, Q126, Q128, Q131, Q140, Q146,
Q147, Q152, Q167, Q168, Q171, Q172 and Q177 on 2026-12-22 (`QUESTIONS-ANSWERED.md`; what is built of them: `QUEUE.md`,
"E24 M8 T10", and "The last task"): his answer goes before the recommendation here (Q152's and Q167's differ).

*The map from its host*

1. **A host's map's bounds** (T2, T9; design-m8 §8.6, §8.10, §8.51): a file of 1 MiB, 4 MiB inflated (the
   largest shipped map: 0.5), no more heroes than the rules have, 256 towns; sent within 60 s, a
   piece at least every 10 s, one upload an address, four a server; a refusal names its kind
   only. The original sends any map.
2. **What the guests see of the host's maps** (T7b; §8.42, §8.43): the host's word until Begin, when
   the server compares the file and refuses another map. The heroes offered are not compared: a
   false list can show a wrong offer, never start a wrong game.
3. **What becomes of a custom map** (T2c3, T9; §8.9, §8.10, §8.51): its players can fetch it after the
   game. A game begun from the setup takes no spectators and its replay is never listed. The maps
   beside archived replays take 1 GiB for the listed and 1 GiB for the closed, the oldest going
   first; a client can still push others' replays out by their count, and `<data>/void/` has no
   bound. A shipped map saved again, or HotA's, counts as custom.
4. **Not in a network game** (T7c, T7d; §8.46, §8.47): Random Map (`MCL-STUB-50`: with E14's generator),
   a game from a save, a choice of the server's rules (the first listed is taken).

*What a seat is told*

5. **The map's texts** (T3b, T9; §8.12, §8.51): each cut at 4 KiB, 64 KiB a message (the longest shipped
   one is 1.3 KB). A guarded event's text and rewards are not shown (`MCL-STUB-14`).
6. **Another's hero come into sight** (T5b3; §8.21) faces right until its first step; one whose type is
   not told is not drawn. An ally's hero out of its town's garrison is missing until something
   shows it anew (the adventure lane's inbox).
7. **Every server game looks like a SoD map** on the hero screen (its background, the fifth misc
   slot), an RoE or AB map too: the wire does not name the edition (T5a; §8.19). *Better changed, small.*

*The others' turns*

8. **The look of another player's turn** (T5b2c1, T9 fm1; §8.24, §8.51): no shield over the minimap for a
   computer's turn, the cursor shown while a hero walks in sight, the turn's panel and music kept
   when you select a hero or a town; a command without a step in sight shown in the messages'
   order. Not read for a network game: compare with the kit `m8-net`.
9. **Your screens on another's turn** (T5b2c3, T9 fm2; §8.26, §8.27, §8.51): the changing controls off, as the
   original's. A town opened shows no visit's boxes, an army slot's press does nothing, the hall
   marks what *your* treasury can pay (MCL-Q105 (a): the original's would tell another's means). A
   waiting town screen closes when *any* town of yours is lost; a town taken in your own turn cannot
   be chosen from its slot until your next day.
10. **Allies** (T5b2c; §8.24, §8.25): an ally's meeting does not open its exchange screen on your machine
    and a click on an ally's town does not select it; the original does both. Not on the wire, no stub.
11. **The hot seat's replay of the others' moves** (your MCL-Q97 (b); the original replays nothing;
    design §5.50): after the cover, played as a computer's turn: its walk speed, its track, the busy
    cursor, hidden by Blackout Computer; kind 5 for a human with its sand and glass hidden.

*The clock*

12. **[LOOK] Turn time spent before you can play** (T5c, T9; §8.31, §8.37): the server starts your turn as
    the one before ends. Your own "time has expired" box (15 s), the others' walks still playing and
    a duel's result window come off it: 45 s of 60 were left in the runs. *Recommended:* MCL-Q167
    (b), your next turn closes the box once it stood 3 s; MCL-Q168 (b), the server waits, 15 s at
    most, for the view to begin the turn.
13. **[LOOK] A screen left open as your own time runs out** (T9's R4-4; §8.33): it stays open, its
    commands refused, the expiry's box only at its close; the original closes it at once. M6's closure
    fixes it for every screen (`map-client/e24-m6-t8-host`). *Recommended:* the hand test after its merge.
14. **Battle clocks as warnings** (T6b2; the original has none; §8.37, §8.55): since the second hand test no
    limit unless the server sets one; then in the chat over the battlefield, your own side's only, by
    the turn timer's schedule, again after an increment lifted it; one line of our words at the end.
    A host's own choice of a limit: MCL-Q190.
15. **A level-up's own 60 s** (T6b3; §8.38): warned of by the turn's words, seen once the dialog closed; at
    the end it closes with the server's choice and no box. The wait for another's level-up is built
    from a reading, its creature another each time (MCL-Q109 (a)). The setup has no place to set or
    show these times, nor the battle's.
16. **The turns' clock runs with every seat away** (T5c; R5-8): an outage of the server's network ends
    turn after turn until the game pauses after 30 minutes (`empty_game_ms`). *Better changed, small:
    no turn's time while no seat is held.*

*The chat*

17. **[LOOK] No chat in a battle** (T5b2c4; §8.30, §8.37): nothing can be typed there and the others' lines
    show when the map returns, though a duel holds both players for minutes; only what the
    connection does (a seat away, back) goes into the battle's log. The original's battle screen draws
    the chat and has an edit of its own (read in part). *Recommended:* the lines in the log at least.
18. **The chat's rules** (T5b2c4, T7d, T7e; §8.29, §8.30, §8.47): 1 to 126 characters, three lines a second,
    seats only, never recorded, no mute, no whisper in the setup. A ping is answered by the
    server under your own name (*recommended* MCL-Q131 (b): a word for the server). The map's chat
    opens with the lines of the wait at Begin alone (MCL-Q140 (a)). `MCL-STUB-36`: no cheat codes, an
    overlong line drawn cut, long lines counted as one.
19. **Names after a restart** (T7e; §8.48): the setup's names live in each client: one started again
    shows the colours'. *Better changed, small: the server keeps them.*
20. **Enter on the map** with nothing open does nothing; the original's moves the view (recorded, not
    read). *Recommended:* MCL-Q108 (a), read and built.

*The connection, leaving and the end*

21. **[LOOK] Each command holds the window for a round trip** (T5a; §8.19): a walk, a purchase, a battle's
    action wait for the server with the window standing still: unnoticed on one PC, felt from about
    100 ms, up to 60 s on a line gone silent. Against "no freeze". *Recommended:* as it is for the kit
    `m8a`, changed before play over the internet.
22. **[LOOK] A spellcaster waits for its turn** (T8a; §8.50): the aims ask the server for each spell's
    targets, ten a second: about two seconds with twenty spells, each turn. *Recommended:* MCL-Q171
    (b), one message for all targets, with the server lane's next protocol version.
23. **A lost connection** (T8a, T8b; §8.50; MCL-Q146, Q147; Q150 (a) answered by the user): the client dials again by itself until the
    server refuses, a line in our words at the loss and the return, commands refused meanwhile; the
    others hear who is away, for how long the seat waits (five minutes) and who is back, at each
    drop (MCL-Q177 (a)). The original ends the program and gives the seat to the computer at once.
24. **[LOOK] A choice open when a seat comes back to a new view** (T8a; `MCL-STUB-58`): after a server's
    restart, or with a client started anew, an open level-up, chest or School is answered for the
    player, the level-up with its first skill. *Recommended:* MCL-Q172 (b), the box at the view's start.
25. **[LOOK] A stopped game is lost after three days** (T8b; Save's stop itself answered by the user, MCL-Q148 (b)): a
    server's game has no save file: the host's Save pauses it for everyone (another's asks the host),
    any seat's return goes on. It pauses by itself 30 minutes after everyone left; after 72 hours it
    is void (`paused_game_ms`, the server lane's default), where the original's players go on weeks
    later. *Recommended:* 30 days or more by default.
26. **Main Menu and Quit give up the seat** (T8b; answered by the user, MCL-Q149 (a)), as the original's; the window closed, a
    crash or a cut line keep it five minutes. The tokens stay in `seats.toml` beside the pins, the
    file its owner's alone.
27. **Eliminated, or at the end** (T8b; §8.50): an eliminated player leaves (answered by the user, MCL-Q151 (a)); three winners'
    names join as "A, & B, & C" (*recommended* MCL-Q174 (b), mended); an ended game stays ten
    minutes for a seat away at its end; a town never seen has no name in a goal's box; a record shows
    no days left (`MCL-STUB-4`). The hot seat gained the eliminations' and the end's boxes with it.
28. **A battle whose other human leaves** is played on by the computer (MCL-Q152 (a)); the original undoes
    the turn, or counts it as a retreat.

*Battles*

29. **Attacked while waiting** (T6b1, T8a; §8.36, §8.49): no box and no cover, as the original; the view goes
    to the attacked hero only where no walk was in sight (the original's always does). A battle
    already over on the server is still played to you.
30. **Auto Combat over a server** (T6c; §8.39): the surrender offer's time running out retreats; its question
    may come once more after a server's restart; off between two humans, as the original's.
31. **Quick Combat** (T6c; §8.39; the result window's clip since §8.54): a hot seat's record lacks the
    question (`MCL-STUB-40`), the arrow under its boxes.
32. **Two sounds open since M5:** every battle starts with the same sound and track (*recommended*
    MCL-Q96 (a), varied); a track asked for as the window loses the focus still comes (MCL-Q95 (a)).

*The setup and the entry*

33. **[LOOK] The network screens were never compared with the original** (T7c to T7e; §8.46 to §8.48): Wine
    opens no session, so the list with rows, the scenario screen as host and guest, the chat, the
    waits and the corner windows are drawn from readings. *Recommended:* the kit `m8-net`'s 31 shots,
    at first the disabled bars, the system's mark, the names' columns.
34. **[LOOK] A newcomer re-seats everyone** while the host's options are closed (T7d): the colours given by
    the flags, and the towns and heroes chosen with them, are lost without a word, as in the
    original. *Recommended:* MCL-Q130 (b), the newcomer alone seated (one condition on the server).
35. **The Multiplayer dialog** (T7c; §8.46), as the original's meanwhile. *Recommended to change:* the line
    "Your IP Address:" names the server (MCL-Q122 (b)) and shows each time (Q123 (b)), the last of more
    than twelve games can be reached (Q125 (b)), a game not opened says so (Q127 (b)). *As built:* the
    connection types off without a name (Q124 (a)), Search opens that server's list (Q126 (a)), a
    server that is down leaves stage 2 open (Q128 (a)).
36. **The server's address** (T7c; §8.46): `--server` or `settings.toml`'s `[network]`, by hand, else Search;
    port 7878 unless given. No page to edit it.
37. **A choice shows once the server took it** (T7d; §8.47), a round trip later; a hero another colour picked
    is refused. The original applies it at once and trusts any machine.
38. **Leaving the setup and Begin** (T7b, T7d; §8.42, §8.44): a dropped connection leaves its slot; a guest
    without a colour is sent away at Begin (the original's), colours nobody holds are the
    computer's; a seating anew sets a moved player's town and hero to Random (ours).
39. **A computer-only colour as a human's seat:** refused in the setup, still allowed in a game made
    without it. *Recommended:* MCL-Q100 (a), refused there too.
40. **Names** (T7b, T7c, T9; §8.42, §8.46): 1 to 19 characters where the edit takes 20 (the last is cut:
    *better changed, small*); two alike allowed; a name is its player's word, an account's too; the
    host cannot empty a slot.
41. **Two waits without a true share** (T7b3, T7e; §8.45, §8.48): a guest has the whole list of 159 maps after
    about seven seconds; its loading bar at Begin stands still until all is there, and no "Sending
    data" window lies over the loading screen (the user's call, 2026-12-22; `MCL-STUB-54`).

*The server's operator*

42. **The times** (T7b, T8b, T9; §8.42, §8.50, §8.51): a connection that only lists games stays an hour, else 60
    s; a setup ends after 4 hours, or with a restart; it counts among the server's 16 games and an
    address's 2; 512 maps in a list; a turn's duration has no ceiling of the operator's.
43. **The rules for hosts' maps** (T2, T4; §8.6, §8.17): with none configured no one can host; computers see
    only their own side by default, where the original's see all; fixed seeds are for tests (a
    warning at the start); rules taken away or a stored map lost void their games.

*Older than M8*

44. **A click on a wandering monster's own tile** from farther than one tile showed no path (since E08): done
    2026-12-23 (design-m8 §8.62).
