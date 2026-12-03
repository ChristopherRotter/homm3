# E27 — The game shell: main menu and the screens outside play

Status: **refined** (2026-11-12, M0, with the user); **M1 to M4 closed** (2026-11-13, -17, -19,
-21; `E27-archive.md`); the shell's own crate and Begin calling play done (2026-12-01); **M5
refined** (2026-12-01, M5 T0, decisions 79 to 100); M5 T1a, T1b, T1c1, T1c2, T2a, T2b1, T2b2,
T3a and T3b done (T3 cut in two, decisions 96 to 100); next **M5 T4** (`docs/lanes/client/QUEUE.md`).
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

The user, 2026-12-01 (M5 T0, once the shell hosts play; `CLT-Q174` to `CLT-Q177`):

79. **Play hosts the shell's dialogs** (CLT-Q174 (a)): play's API (`h3_map_client::play`) gains a
    small trait through which the shell hands play its in-play dialogs (the system options, Save's
    scenario screen) as elements play hosts over its running map, as it hosts a battle (the map's
    animations go on under them, `adventure_tick`, design §4.2); the dialogs' code is the client
    lane's, play's change built by this lane `cross-lane` in `h3-map-client` with the user's
    consent (the map-client lane's inbox told). Not chosen: play ending and resumed by the shell;
    the map-client lane building the dialogs from this lane's models.
80. **A scenario's end: the boxes play's, the screens after it the shell's** (CLT-Q175 (a); the
    original's split, design §5.1 to §5.3): every box in play (GENRLTXT 96, 6, 7, 8, 9, the
    conquest's 660, §5.2's conditions' texts once E10 increment 2 tells them) is the map client's,
    as `MCL-STUB-4`'s warnings already are; play then ends with the result (a new `End`, M5 T1)
    and the shell shows the lost or won screen, the score screen, the entry and High Scores. The
    `end` group's box shots are the map-client lane's to compare (its inbox). Not chosen: the
    shell drawing the boxes over play's last frame.
81. **The end screens built before E10's score** (CLT-Q176 (a)): the lost and won screens, the
    entry and High Scores built and compared now; the score's values the engine's once E10
    increment 2 reports them (CLT-Q105), a `CLT-STUB` until then (`CLT-STUB-16` planned at T6); M5
    may close with it named. Not chosen: the won screen waiting for E10; the formula in the shell
    meanwhile.
82. **A loaded game played in M5, its humans as saved** (CLT-Q177 (a)): play's entry for a loaded
    game (`save::Loaded`) built by this lane `cross-lane` in `h3-map-client` (T1), Load Game's load
    played from it (T5); a load whose names change the humans (CLT-Q160 (a), CLT-Q170 (a)) keeps
    the notice until the adventure lane's step (`CLT-STUB-13` narrowed). Not chosen: the task
    waiting for the engine's step; outside M5.
83. **M5's tasks in the order proposed; T1's cut at its start** (the user, as recommended for the
    order; T1's cut, offered as the API first and the replay into play second, or whole, left to
    T1's start after a measure of the code).

The user, 2026-12-01 (M5 T1a's start):

84. **T1 cut in three** (as recommended, after a measure of the code): T1a play's data hooks (the
    scenario's end with its result, the restart's setup with the draws fixed, a loaded game's
    entry), T1b the hosted dialogs' trait (the System Options button and its hotkey handing the
    frame and the input to the shell's element over the running map, the settings in and out, a
    stub element until T2), T1c the replay into play (the headless in-play loop, `drawn`'s in-play
    shots, the masks, the map-client lane told). Not chosen: the whole API in one task; the trait
    first.
85. **Restart keeps the drawn starting hero too** (CLT-Q178 (a); design §4.6: the original's
    restart copies each colour's faction and first hero back): the restart's setup fixes each
    player's Random town and its starting hero's draw (the engine's pick, where the offer still
    holds that type) as the first game drew them; the map's other draws new with the new seed.
    Not chosen: the towns alone, as CLT-Q97 (a) was worded.

The user, 2026-12-02 (M5 T1b's start):

86. **T1b whole, `cross-lane` in `h3-map-view` too** (as recommended): the System Options button's
    hook in the map-client lane's timeline (in play it asks the host for its dialog, as the
    timeline asks it for a walk, End Turn or a battle; outside play the button stays unbuilt),
    built by this lane with the label `cross-lane`, the map-client lane's inbox told; T1b in one
    pull request. Not chosen: play's window catching the button and its hotkey itself; the hook
    asked of the map-client lane and waited for; T1b cut in two.

The user, 2026-12-02 (M5 T1c's start):

87. **T1c cut in two** (as recommended, after a measure of the code): T1c1 the headless play (a
    window with no display in the common `h3-sdl`, its clock and inputs the recipe's; the shell's
    replay handing a begun game to play's own code at the loading screen's black; `drawn` listing
    and recording the in-play shots), T1c2 the measure under Wine (the original's in-play frames,
    a mask per shot where play's map cannot be the original's, the questions, the inboxes' T6c and
    T6d, the map-client lane told). A small `cross-lane` touch of play's code allowed in T1c1,
    the map-client lane's inbox told (none was needed). Not chosen: T1c whole; three parts.
88. **The first box play does not show is passed over** (CLT-Q179 (a)): the map's timed events of
    day 1 open a single game's first box in the original, which play does not show yet
    (`MCL-STUB-8`); the replay passes over an OK's press that finds no box before play's first
    input (no input given, the clock on by the input's step), listed as a `pass` line that
    `drawn` prints; dropped when the map-client lane lifts `MCL-STUB-8`. Not chosen: a stop there
    (no in-play shot before the stub's lift).

The user, 2026-12-02 (M5 T1c2):

89. **Play's map fades in at its start, built by this lane `cross-lane`** (CLT-Q180 (a)): the
    original fades a single game's map in after the loading screen's black (whole 100 ms after
    it, two 50-ms steps; its 180-ms redraws on a grid from Begin's time); play draws it whole at
    the black, so every in-play shot is 100 ms early. Built in play's start (`h3-map-client`,
    the label `cross-lane`) at T2's start, with play's start pointer (decision 90); the
    map-client lane's inbox told. Not chosen: asked of the map-client lane; no fade, 100 ms early
    taken as a match. *Corrected at T2a* (recorded `scr-start`): the redraws' grid runs from the
    first box's close, which play passes over (`MCL-STUB-8`), not from Begin's time; play's runs
    from the fade's end (the same in `opt-first`, its box closed there), and no grid was built.
90. **Play's own differences to the map-client lane** (CLT-Q181 (a)): the cursor at the
    harness's park until the first move (this lane's, with decision 89), Move Hero under a hot
    seat's first cover, the cover's wait without sound: the map-client lane's inbox (2026-12-02).
    Not chosen: this lane fixing all three when its tasks need them.

The user, 2026-12-02 (M5 T2a):

91. **T2 cut in two** (as recommended): T2a play's start (`cross-lane` in `h3-map-client`: the
    map's fade in, the window's pointer; `opt-first`'s `map` exact at t700), T2b the system
    options dialog (exact against `opt-first`, `opt-rows`, `opt-bars`; cut again at its start if
    it is large). Not chosen: T2 whole; T2a with the dialog's rows, boxes and bars, the popups
    and presses a T2c.

The user, 2026-12-02 (M5 T2b's start, T2b1):

92. **T2b cut in two** (as recommended): T2b1 the dialog drawn (its rows, boxes and bars on a
    release, the no-sound box in the original's profile, Return and Escape, Save; the settings in
    `settings.toml`, handed to play; exact against `opt-rows`, `opt-bars`, masked as `opt-first`'s
    `map` and recorded again), T2b2 the held presses with their samples, the right press's
    popups, `opt-first` whole and the recording in another colour than Red. Not chosen: three
    parts (the bars a part of their own); T2b whole.
93. **Play's own differences under the dialog fixed here, `cross-lane`** (CLT-Q182 (b)): the
    arrow over the dialog the adventure cursor's (`mouse_set_cursor(0, 1)`: design §4.1's reading
    corrected), the default cursor's under a box over it; at the dialog's close the screen drawn
    whole (the status bar's hint hidden) with the arrow at the mouse, at the close's millisecond
    (the timeline told it). The map-client lane's inbox told. Not chosen: the arrow here and the
    hint to the map-client lane's inbox (recommended); both to its inbox, masked meanwhile.

The user, 2026-12-03 (M5 T2b2's start and its first comparison):

94. **T2b2 taken whole** (the user, not the recommended split: the presses, the popups and
    `opt-first` first, the press samples over play and the other colour a T2b2b): the held
    presses, the right press's popups, `opt-first` masked around the dialog and recorded again,
    the press samples heard over play, a recipe in another colour than Red.
95. **Play's host under a hosted dialog, `cross-lane`** (as recommended; decision 93's class):
    the drawn arrow at an even x in the original's profile (its drawing bug, as play's own
    cursor: `Rules::drawn_at`), no cursor while a help popup shows (`popup_run_held`,
    `Dialog::hides_cursor`), the dialog's press samples played by play's audio as its own
    buttons' press (`Dialog::sounds`, `Cue::Effect`). The map-client lane's inbox told. Not
    chosen: the cursor here and the sound to the map-client lane's inbox; all three there, the
    arrow masked meanwhile.

The user, 2026-12-03 (M5 T3's start):

96. **T3 cut in two** (as recommended): T3a the questions (GENRLTXT 579 for Load, Main Menu and
    Quit by button and hotkey, OK, Cancel and Escape; Restart's 68 inside the dialog, the
    original's order for the comparisons) and the three ends (Load Game's menu, the main menu,
    the program's end), the hardware cursor under a box and a popup (`cross-lane` in play's host,
    the user's consent; decision 93's class), exact against `opt-questions`, `opt-load` and
    `opt-quit`; Restart's OK ends play with T1a's restart at once (a new seed, the drawn starts
    kept), `CLT-STUB-18` narrowed to its loading screen and fade. T3b Restart's loading screen,
    its fade and the hot-seat restart recorded (§6.4), exact against `opt-restart`. Not chosen: T3
    whole; the questions alone first; Restart's OK the stub's notice until T3b.
97. **Play's end fade to T3b** (as recommended; found at T3a's first measure): the original fades
    the screen out after every end of play (§5.3's 0x602C50 (1, 4, 0), `screen_fade_out`: shifts
    0, 1, 2 at 50 ms, then black) before the next screen; Restart's loading screen comes after the
    same fade. T3a is exact against `opt-questions`' in-play shots (21 of 22) and `opt-load`'s
    question; the fade and the three shots after play (`opt-questions`' `main-menu`, `opt-load`'s
    `menu`, `opt-quit`'s `ending`) are T3b's. Not chosen: the fade in T3a.

The user, 2026-12-03 (M5 T3b's start):

98. **T3b taken whole** (the user, not the recommended cut into T3b1, the end fade and the three
    shots after play, and T3b2, Restart's loading screen with the hot-seat restart recorded).
99. **Play shows the close's redraw before an ending close, `cross-lane`** (as recommended;
    decision 93's class): the original fades out the map as the close of the dialog that ended
    play draws it whole (the hint hidden, its arrow over it unfaded), which play's timeline
    already draws (`close_dialog`) but play returned without showing it; play now shows it once
    before it returns (`h3_map_client::window`), and the shell fades the window's last frame
    (`h3_sdl::Window::shown`, additive). The map-client lane's inbox told. Not chosen: the shell
    keeping the map under the dialog itself (the hint and the map's draws its own).
100. **The hint after a restart: the map-client lane's** (CLT-Q183 (a), as recommended; found
    under Wine at T3b, §4.11): the original keeps the adventure screen's last hovered button across
    a restart and shows no hint for it again; play's own (its mouse-over), to its inbox, the
    map-client lane deciding (fixed, the original's for the comparisons only); `opt-restart`'s
    `closed` masked at the status bar meanwhile. Not chosen: built here `cross-lane`; the client's
    hint kept with the shot not exact.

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
- HD layouts and graphics options beyond `faithful` (E29).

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
| M5 | (refined 2026-12-01, M5 T0) **In play** (decisions 69, 79 to 83): play's hooks for the shell, the system options in play, Save from play, Restart, a loaded game played, the end of a scenario's screens after play |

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

### M5 — in play (refined 2026-12-01, M5 T0)

Decisions 69 and 79 to 100 bind it: the screens play reaches (the system options, Save from play,
Restart, Load from play and a loaded game played) and the screens after play's end (the lost and
won screens, the score, the entry, High Scores). Play's own boxes, a scenario's end included, are
the map client's (decision 80). Each screen exact against its group's shots, now through play: the
shell's recipes replayed on into play (T1). The readings: design §3.6 (the save mode), §4 (the
system options, the save, the restart), §5.3 to §5.6 (play's end, the lost and won screens, the
entry); §6.4's leftovers recorded by the task that builds each screen (the system options in
another colour than Red, the hotkeys' press frames, a hot-seat restart, a 40-character name).

- **What it rests on:** the shell on top and Begin calling play (done 2026-12-01: `E27-log.md`,
  "Before M5: the shell's own crate", "Before M5: Begin calls play"); the engine's end (E10
  increment 1, protocol v92: `PlayerDefeated`, `LastTownLost`, `DaysLeft`, `GameOver { result }`);
  the save file (M4 T3b, its table v2), its name `.GM<n>` counting the humans at the begin
  (CLT-Q169 (b), built with T4's Save); High Scores and their entry's rows (M4 T1a, T1b; Reset's
  newest rows, CLT-Q162 (b)). The prerequisites as M4 T6 recorded them: `E27-log.md`, "M5 T0".
- **Not built here** (others' or later): play's boxes at a scenario's end and the settings'
  effects in play (the map-client lane's inbox; decision 80); the score (E10 increment 2,
  `CLT-STUB-16` meanwhile; decision 81); the step that changes a loaded game's humans (the
  adventure lane's inbox, 2026-11-21; `CLT-STUB-13` narrowed meanwhile; decision 82); the
  computers' turns (E31, through the map-client lane's `MCL-STUB-5`); the starting bonus and the
  handicap (E10 increment 3: `CLT-STUB-9`, `-10`); saves independent of the engine's version
  (CLT-Q173, not refined).
- **Restart** (found at "Begin calls play"; built by T1a, T3a, T3b): play's `End::Restart`
  carries the restart's setup (each Random town and drawn starting hero fixed, CLT-Q97 (a),
  CLT-Q178 (a)); after play's end fade the shell shows the loading screen and its fade and begins
  it again with a new seed (§4.6, §4.11).
- **The recipes:** `options` (7), `end` (30: the after-play parts the shell's, the boxes the map
  client's), `scn-save`, `scn-save-none`, `scn-load`'s `load` clip and `map`.

| Task | Scope | Status |
|---|---|---|
| T0 | M5 refined with the user (decisions 79 to 83, CLT-Q174 to CLT-Q177) | done 2026-12-01 |
| T1a | Play's data hooks (decisions 80, 82, 84, 85; `cross-lane` in `h3-map-client`): `End::Over` with the engine's result, `End::Restart` with the restart's setup (`HotSeat::restarted`: each Random town and drawn starting hero fixed), `Game::played` (a loaded game restored by re-running its commands), `Loaded::for_play` | done 2026-12-01 |
| T1b | The hosted dialogs' trait (decisions 79, 84; `cross-lane` in `h3-map-view` too, the user's consent at its start): the timeline's System Options button and O ask play's host; play's `Dialogs`/`Dialog`, `Closed`, `Settings`; the run over the running map; Save's game (`HotSeat::saved`); the shell's notices (`CLT-STUB-17`) | done 2026-12-02 |
| T1c1 | The headless play (decisions 84, 87, 88): `h3_sdl::Window::headless` (a `Script`'s clock and inputs, the frames kept); the shell's replay's `Stop::Play` at a begun game's black, `h3_client::replay_play` playing the rest in play's own loop at the recipe's clock (`--probes` for play's screens and buttons; the settings' pokes; the first box passed over, `MCL-STUB-8`; a stop under `CLT-STUB-17`); `drawn` lists the in-play shots (3 recorded) | done 2026-12-02 |
| T1c2 | The comparisons measured (decisions 87, 89, 90): the in-play recipes under Wine (as kept); `opt-first`'s `map` masked (12 boxes: the engine's draws, the objects' random phases, the starting bonus) and recorded again, play's pixels the original's 100 ms early (the fade in, CLT-Q180); `end-score-press`'s `turn` and `message` play's own differences (CLT-Q181); the inbox's T6c, T6d placed; the map-client lane told | done 2026-12-02 |
| T2a | Play's start `cross-lane` (decisions 89 to 91): the map's fade in after the host's black, the map's clock from its end, the window's pointer (`h3_sdl::Window::pointer`); `opt-first`'s `map` exact at t700 | done 2026-12-02 |
| T2b1 | The system options dialog drawn (decisions 92, 93; §4.1, §4.2, §4.5, §4.7; CLT-Q102, CLT-Q182): over the map in the viewing player's colours, the rows, boxes and bars on a release (the client never refuses a bar, CLT-Q44 (c); the no-sound box in the original's profile), Return and Escape, Save; Load, Main Menu, Quit and Restart the stub's notice (`CLT-STUB-18`); the settings in `settings.toml` beside the combat options' (`[system]`), handed to play, the recipe's registry the viewer's; `cross-lane`: the arrow over the dialog, the close's redraw; `opt-rows`, `opt-bars` masked around the dialog and exact | done 2026-12-02 |
| T2b2 | The rest of the system options (decisions 92, 94, 95; CLT-Q74 observed): the right press's popups (`Help.txt` 320 to 325, 326 to 367 but 346 to 348), the press samples heard over play, `cross-lane`: the arrow at an even x, none under a popup, the samples played by play; `opt-first` masked around the dialog and exact (75 of 75), `opt-blue` (§6.4, the human Blue) recorded and exact (7 of 7) | done 2026-12-03 |
| T3a | The dialog's questions and ends (decision 96; §4.2, §4.3; CLT-Q98): GENRLTXT 579 for Load, Main Menu and Quit (buttons, hotkeys, OK, Cancel, Escape), Restart's 68 inside the dialog (the original's order, the dialog gone and Cancel back to the map, for the comparisons), Return and Escape; Load to Load Game's menu, Main Menu, Quit; Restart's OK T1a's restart at once (`CLT-STUB-18` narrowed to its loading screen and fade); `cross-lane`: the hardware cursor under a box over the dialog and hidden under a popup (decisions 93, 95); the shell's replay going on after play's end; exact against `opt-questions`' in-play shots and `opt-load`'s question (decision 97) | done 2026-12-03 |
| T3b | Play's end fade and Restart (decisions 96 to 100; §4.3, §4.6, §4.11, §5.3; CLT-Q97, CLT-Q178, CLT-Q183): play's last frame faded after every end of play (`Ending`; `cross-lane`: play shows the close's redraw first, `h3_sdl::Window::shown`), the next screen's default arrow; a restart's loading screen and fade, the game again from play's setup, a new seed (`CLT-STUB-18` lifted); `opt-quit` and `opt-restart` masked and exact (but `opt-restart`'s `map`: `MCL-STUB-8`), `opt-questions`' `main-menu` and `opt-load`'s `menu` exact; `opt-restart-hot` recorded (§6.4) | done 2026-12-03 |
| T4 | Save from play (§3.6, §4.4; CLT-Q169 (b)): the scenario screen's save mode over play (the list with the name's strip, rows to the name, the keys, Delete in the edit, the overwrite question both ways, a new name), the save written (the engine's replay so far and the client's table, `<name>.GM<n>` by the humans at the begin), GENRLTXT 351, back to play; exact against `scn-save`, `scn-save-none` | after T3b |
| T5 | A loaded game played (decision 82; CLT-Q160 (a), CLT-Q170 (a)): Load Game's load into play through T1's entry (the loading screen and fade as a begin's), the humans as saved; a load whose names change the humans the notice until the engine's step (`CLT-STUB-13` narrowed); Load from play (T3) into it; exact against `scn-load`'s `load` clip and `map` | after T4 |
| T6 | The end of a scenario after play (§5.3 to §5.6; decisions 80, 81; CLT-Q99, Q100, Q105, Q106): from play's end with its result (`End::Over`, T1a; the end facts of E10 T4 and T6a in `QUEUE-ARCHIVE.md`, 2026-12-01), the lost screen (`LOSEGAME.SMK`, `UltimateLose`, the skip after 1.5 s), the won screen (`hsAnim` and `hsloop`, Win Scenario, the score screen; the score `CLT-STUB-16` until E10 increment 2), the entry (the name, OK and Enter, an empty name), High Scores with the new row and the eleventh row; the viewer driven by each recipe's end facts (the recipes poke the original's state, which the engine's game cannot take); exact against the after-play parts of `end-conquest`, `end-score-press`, `end-eleventh`, `end-week`, `end-lost-week`, `end-lost-skip` | after T5 |
| T7 | M5's closure and E27's: fresh reviewers, M5's review list, every recipe played again under Wine, M5 to the archive, the README's and BACKLOG's rows (`shared/`); what stays stubbed named (`CLT-STUB-16`, `CLT-STUB-13` narrowed, `CLT-STUB-9`, `-10`, `-12`) | after T6 |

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
