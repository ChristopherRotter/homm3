# E27 — The game shell: main menu and the screens outside play

Status: **done** (2026-12-04, M5 T7): M0 (2026-11-12), M1 (2026-11-13), M2 (2026-11-17), M3
(2026-11-19), M4 (2026-11-21), the shell's own crate and Begin calling play (2026-12-01), M5
(2026-12-04, T1a to T7). Each closed milestone's tasks with their dates and the decisions 9 to 117:
`E27-archive.md`. Its open threads were placed at its closure (below, "Placed at the closure").
Lane: **client** (E17 closed 2026-11-12; E24's hot seat, M5, consumes the scenario setup; the
map-client lane is consulted). Follows E17 (the battle client: its compositor, SDL adapter, string
catalogue and capture harness). Working detail (readings, the clips, layouts):
[`E27-design.md`](E27-design.md); done tasks in full: [`E27-log.md`](E27-log.md).

## Goal

Every screen of the original that is not play itself, recreated truthfully to the pixel and the
frame, as E17 does for the battle and E24 for the adventure map: from the first frame after
the start, through the main menu and the screens it opens, to a game's begin and, after play,
the way back. A player starts the client, picks a scenario, sets up a hot-seat game and plays it
(E24 M5), with no tool from the harness in between. The scope here is the **faithful
recreation**; the lobby, the ladder and the server browser come later (E28), the campaigns'
screens with the campaigns (E20).

## Decisions

The user, 2026-11-03 (the draft):

1. **A new epic**, not a milestone of E17 or E24: the screens outside play have no home in
   either (E17's "Later" lists the client's options and video; E24's M5 only the handover and
   the hero, town and kingdom screens "as play needs them").
2. **Assigned to the client lane once E17 closes** (E17 closed at its M7 T4, 2026-11-12).
3. **Faithful recreation first.** Lobby, ladder and server browser integrations are a later
   increment, after this epic's screens exist (E28 and E21 build on them). Their look is new
   design (E28).

The user, 2026-11-12 (M0; the questions `CLT-Q79` to `CLT-Q83`, `lanes/client/QUESTIONS-ANSWERED.md`):

4. **The setup is the engine's `h3_game::GameSetup`** (CLT-Q79): the scenario screen fills the
   setup the map's import gives, through the engine's own functions (`GameSetup::offer`, the
   faction choice, `validate`); what it lacks today (the starting bonus, the handicap, victory and
   defeat) E10 adds to `GameSetup`, and the shell stubs it until then. No new crate for the setup
   and no engine change ahead of E10. The shell's state between screens is the client's; where
   its code lives (an existing crate) is settled at M2's T0.
5. **The clips are played, Smacker included** (CLT-Q80): the start's first clip (the 3DO logo),
   the high scores' animation, the loading bar and the credits' clip exist only as Smacker, so a
   port of FFmpeg's Smacker decoder (LGPL-2.1-or-later, as `h3-bink` is FFmpeg's Bink: CLT-Q29),
   in a crate of its own, checked frame for frame against the game's `SMACKW32.DLL` under Wine
   (as `bink-check.sh` checks `BINKW32.DLL`), in M2. The original's order holds: a clip's Bink
   version where both exist (`video_open` 0x44D5A0).
6. **What the engine lacks: the screens built, the effect stubbed** (CLT-Q81): the starting
   bonus, the handicap, victory and defeat (the end screens, the high scores' entry) and the
   computer players (no adventure AI: E13) are drawn and chosen as the original's, recorded in
   the setup where it has a field, each missing effect a `CLT-STUB-<n>` until E10 (E13 for the
   computer's turns); the adventure lane's inbox has the list (2026-11-12).
7. **Four milestones after M0; no campaigns** (CLT-Q82): the campaign selection, the in-between
   screens and the campaign clips move to E20 with the campaigns' rules. New Game's and Load
   Game's Campaign entries are drawn and lead to a stub until E20.
8. **The agent's defaults, kept** (CLT-Q83): the installation's (Complete's) menus only, RoE's and
   AB's are E11's; the saves are the engine's own adventure record (`h3-files`' replay format: the
   map, the difficulty, the seed and the commands; a load replays it; what it lacks of a setup's
   choices is settled at M4's T0 with the adventure lane), the original's `.GM1`
   saves not listed (E19); the original's entries the client cannot serve (the network modes, the
   tutorial) are decided at T1a from the reading, each a `CLT-Q`; which maps the scenario list
   shows (8 of the 160 shipped maps import whole today) is decided at M3's T0 (decision 44: all
   160).

**Decisions 9 to 78** (M1 to M4: the tasks' cuts, the oddities' answers, M2's to M4's
refinements and review lists) were moved verbatim to `E27-archive.md`, "Decisions 9 to 78"
(2026-12-01, M5 T0: the epic past its size aim); "decision 44" is found by `git grep -n '^44\. '
docs/epics/E27-archive.md`. Those M5 builds on: 14 and 15 (the system options and the menu in
play read; Video Quality honoured, CLT-Q96; the restart as the original's, CLT-Q97; Restart asking
inside the dialog, CLT-Q98), 17 (the high scores' eleventh row, CLT-Q99), 20 (a single scenario's
player name, CLT-Q100; the boxes and bars acting on a release, CLT-Q102), 21 (CLT-Q103 to Q106:
the shell's code as the battle's; the score the engine's, CLT-Q105; one box for two victories,
CLT-Q106), 24 and 27 (a Smacker clip's colours; every clip's sound at the effects setting), 44
(Options one dialog over the map client's screen, CLT-Q136), 48 (the client draws whole,
CLT-Q138's class), 69 (M5 in play; a save the engine's replay extended, CLT-Q155, CLT-Q156), 76
and 78 (the names decide who is human after a hot-seat load, CLT-Q160 (a); CLT-Q169 (b),
CLT-Q170 (a), CLT-Q173).

**Decisions 79 to 117** (M5: play hosting the shell's dialogs, the end's split, the tasks' cuts and what their measures found, the closure's answers) were moved verbatim to `E27-archive.md`, "Decisions 79 to 83 and 101 to 117" (2026-12-04, M5 T7, the epic's closure; 84 to 100 were moved at M5 T4a); `git grep -n '^116\. ' docs/epics/E27-archive.md` finds one.

E17's binding decisions hold here as in E24 (`docs/epics/E17-clients.md`, "Decisions"):
exhaustive, automated diffs against the original's captures under Wine; the original's drawing
bugs fixed, reproduced for the comparisons only (`h3_render::Bugs`); every text through the
string catalogue; every oddity of the original an open question (the lane HANDOFF's autonomy
contract).

## Scope (read from the original at M1; names are the original's as far as known)

Each screen is read from `Heroes3.exe` and its assets (`docs/exe/map.toml`), captured under
the harness as a reference, and compared at the pixel. Where the editions differ (RoE, AB,
SoD) the shipped installation decides; E11 owns historical differences.

- **The start:** the clips before the main menu (the 3DO and NWC logos, the intro: `3DOLOGO`,
  `NWCLOGO`, `H3INTRO`; `H3X1intr` is not played at the start), skipping them, the loading bar
  (`loadbar.pcx` and `loadprog.def`), the main menu and its buttons, its music. The clips:
  design §1; the reading: design §2.
- **Start-up loading** (E17's CLT-Q2, placed at its M7 T4): the archive set read by the LODs'
  tables at start and a batch's entries by their ranges (`h3_formats::lod::LodTable`), `h3-view
  gate` measuring it; `lanes/client/NOTES.md`, "Assets and archives".
- **New Game and Load Game:** the choice of single scenario, multiplayer, campaign (a stub until
  E20) and the tutorial's place (T1a1: drawn, a stub, CLT-Q84).
- **Multiplayer's hot seat:** the names' dialog; the other modes drawn and stubbed (decision 10;
  design §2.6, §2.7).
- **Scenario selection:** the list with its filters and sort, the scenario's information, the
  difficulty, the players' setup (colour, human or computer, town, hero, starting bonus,
  handicap, as the original offers them), the advanced options, the map's description, and a
  game's begin: the filled `GameSetup` handed to the hot seat (E24 M5). The random map's tab is
  read and decided at T1b (the engine has no generator). The E17 design's hot-seat flow (design
  §6.3) is the start of the reading.
- **Load Game and Save Game:** the lists, the dialogs, the engine's adventure record as the file
  (decision 8).
- **Options:** the system options dialog (volumes, speeds, the original's settings), wherever the
  original reaches it (T1b: the adventure screen alone; M5's with the menu in play, decisions 44 and 69). From E17 (placed at its M7 T4): the volume settings (0x5996C0) and a
  track resuming where it stopped (0x59AA82), the client's own options beside the original's
  (CLT-Q25's step of a two-hex stack one hex back by the mouse, a gameplay option off by
  default); `lanes/client/NOTES.md`, "Options and layouts". The settings in the client's own
  file, never in the installation.
- **The system menu in play** (save, load, restart, main menu, quit; over the map client's
  adventure screen, with the map-client lane) and **the end of a scenario** (victory, defeat,
  their clips and messages, the high-score entry; the effects behind E10, decision 6). The system
  options and the menu in play: design §4 (T1b3a); the end of a scenario: design §5 (T1b3b).
- **High scores and credits** (design §2.8, §2.9; the scores in the client's own file, the
  defaults `CampHigh.txt`'s; `HSANIM` and `HSLOOP` at a won scenario's end, T1b).
- **Sound and music** of the menus (E17's sound decoders).

## Non-goals

- Lobby, accounts, ladder, server browser, the pause by agreement: E28 (refined after this
  epic), E16 M2 and E21, after this epic's faithful screens (decision 3).
- The campaigns' screens, clips, rules and scripts (E20, decision 7); the original's save-file
  import (E19).
- The map editor and its screens (`h3maped.exe`); a random map generator.
- Playing a game: the adventure map (E24), the battle (E17), the town and hero screens (E24 M5,
  E09); the computer players' turns (E13).
- HD layouts (E29) and graphics options beyond `faithful` (E32).

## Milestones

Each milestone is refined at its own T0 with the user (its tasks into the lane's queue); M1's
tasks are refined here.

| M | Scope |
|---|---|
| M0 | Refinement with the user (done 2026-11-12: decisions 4 to 8, CLT-Q79 to CLT-Q83) |
| M1 | (closed 2026-11-13) **Reading and captures:** the catalogue of the original's screens, each with its entry points, transitions, assets, texts (table and record) and sounds; the clips cut from the user's `VIDEO.VID`; the harness on every screen and its captures; the traps list; the questions the reading finds |
| M2 | (closed 2026-11-16) **The start and the menus:** the Smacker decoder (decision 5); the clips at start and their sound; start-up loading by the LODs' tables (CLT-Q2); the main menu, New Game, Load Game's choice, Multiplayer and the hot seat's names, Quit's question, their hover, press, sounds and music, exact against the captures; the shell's state machine with a headless driver (the text client first, E17's pattern) |
| M3 | (closed 2026-11-19) **A game's setup:** scenario selection, the players' setup, the advanced options, the game's begin (the filled `GameSetup` kept for E24 M5, CLT-Q135; the stubs of decision 6) |
| M4 | (closed 2026-11-21) **Around play, outside it:** High Scores, Credits, the save file (the engine's record with the setup's choices, decision 69), Load Game single and hot seat |
| M5 | (closed 2026-12-04) **In play** (decisions 69, 79 to 83): play's hooks for the shell, the system options in play, Save from play, Restart, a loaded game played, the end of a scenario's screens after play |

### M1 — reading and captures (closed 2026-11-13)

Tasks T1a1 to T3 and the review list (accepted at T3, decision 22): `E27-archive.md` (verbatim);
the build record: `E27-log.md`; the readings and captures: `E27-design.md` §1 to §6 (§6.4: what M2
to M4 still read or record). The shell's recipes (`clients/capture/shell/`) gave T2's kept digests
back at T3, in a fresh sandbox, every recipe but the two full starts.

### M2 — the start and the menus (closed 2026-11-17)

Tasks T1 to T8 and the review list (accepted at T8 with its changes, decisions 42 and 43):
`E27-archive.md` (verbatim); the build record: `E27-log.md`; the readings: `E27-design.md` §7 to
§17. The shell's frame, its start, menus, stubs, Multiplayer dialog and edits are M3's ground.

### M3 — a game's setup (closed 2026-11-19)

Tasks T1a to T7 and the review list (accepted at T7 with its changes, decisions 67 and 68):
`E27-archive.md` (verbatim); the build record: `E27-log.md`; the readings: `E27-design.md` §18 to
§33. The scenario screen, its list, the advanced options, the random map's tab and the begin are
M4's ground (its load mode reuses the list and the options' rows).

### M4 — around play, outside it (closed 2026-11-21)

Tasks T1a to T6b and the review list (accepted at T6 with its changes, decision 78):
`E27-archive.md` (verbatim); the build record: `E27-log.md`; the readings: `E27-design.md` §34 to
§44. High Scores, Credits, the save file (the engine's adventure replay with the setup's choices
and the client's table), Load Game single and hot seat; Load's end keeps the loaded game and who
is human after it for E24 M5 (`save::Loaded`, `save::Humans`).

### M5 — in play (closed 2026-12-04)

Tasks T1a to T7 and the review list (accepted at T7 with its changes, decisions 115 to 117):
`E27-archive.md` (verbatim); the build record: `E27-log.md`; the readings: `E27-design.md` §45 to
§47 (and the sections M5's tasks added to §3 to §5). Play hosts the shell's dialogs (the system
options, Save's screen), the map still under them as the original's (the first graphics option
keeps it moving); Restart, Save, a loaded game played, the lost and won screens, the score and the
entry with High Scores' new row after play.

A task that grows is cut at a seam agreed with the user at its start.

## Dependencies and boundaries

- **E17 closed** (2026-11-12): the compositor, SDL adapter, fonts and string catalogue are used as
  they are; this epic adds screens, not a second renderer. `h3-bink` decodes the Bink clips.
- **E24 M5 (hot seat)** starts its game from the filled `GameSetup` (decision 4); what else the
  hand-over carries (the hot seat's names, the map's file) is agreed with the map-client lane at
  M3's T0 within the existing crates. The system menu in play (M5, decision 69) draws over E24's screen.
- **E10** (adventure lane) adds the starting bonus, the handicap and victory and defeat to the
  engine; **E13** the computer players; until then the stubs of decision 6.
- **The engine and the server** own what a game is: the shell builds a game's setup and hands
  it to the engine (ADR-0009's boundary); no rule lives in the shell.
- **Maps** are read through `h3-map` and the installation copy; the shell never writes to the
  user's installation.

## Risks and known gaps

- **Wine is not Windows** (E17's risk): the captures of menus run on Wine's DirectDraw; the
  menu is the screen E17 already proved exact on, so the risk is small, but a screen that
  runs a clip or a network probe may behave differently.
- **`VIDEO.VID` is 629 MB**, over the staging limit: the shell's clips are copied into an
  archive of their own on the user's computer (done: `shell-videos.vid`, design §1), the computer
  online for it; T1b3b found no clip beyond it (design §5.9).
- **Inert objects on the listed maps** (2026-11-16): all 160 shipped maps import and validate
  (8 at M0), but the objects the adventure lane has not built yet stand as blockers (creature
  banks on 148 maps among them); the list shows every map as the original's (decision 44), so a
  game's begin starts maps that cannot yet be played as the original's (every map's game builds
  at the census's seed; M3's begin shows an engine refusal should one come).
- **Unknown size:** the screens are listed from the code at M1; M2 to M5 are a sketch until then.
- **Saves tied to the engine's version** (CLT-Q173, decision 78): a save is the engine's adventure
  replay, refused once the rules or a state hash version change (its reason on standard error);
  the user plans a rework of the saves to be independent of the engine's version (not refined).

## Placed at the closure

M5 T7, 2026-12-04 (the user took T7 whole, decision 114):

- **Stubs that stay** (commented in `docs/stubs.toml` until `check-stubs` scans `clients/`):
  `CLT-STUB-1` (a server's seat lacks the other hero's Orb and Cloak), `-6` (the Multiplayer
  dialog's network modes: E28 and E16), `-7` and `-8` (Campaign, Tutorial: E20), `-9` (the
  starting bonus) and `-10` (the handicap: E10 increment 3), `-12` (the random map's generation:
  E14's generator, the queue's inbox), `-13` narrowed (a load whose names change the save's
  humans: the adventure lane's step).
- **Lines waiting on the map-client lane's `MCL-STUB-8`** (the original's first box, decision
  107): `adv-begin`'s and `scn-begin-filter`'s `load` and `map`, `adv-hotseat-begin`'s,
  `opt-restart`'s and `opt-restart-hot`'s `map`; `end-score-press`'s `message` is play's own
  (CLT-Q181). The end's boxes (decision 80), the map still under them, and the masks they let
  shrink: the map-client lane's inbox (2026-12-04).
- **Open questions** (built as the original's, blocking nothing): CLT-Q158, CLT-Q159.
- **Later:** the saves independent of the engine's version (CLT-Q173, not refined); the graphics
  options (the first built here: `docs/lanes/client/adr-drafts/0020-amendment-graphics-options.md`,
  into ADR-0020 at the next `shared/` checkpoint; the rest E29 and E32); ranked play in the native
  client E28, refined next by a session of its own; HD's content E29, after E24.
