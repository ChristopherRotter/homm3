# E27 — The game shell: main menu and the screens outside play

Status: **refined** (2026-11-12, M0, with the user); **M1 to M4 closed** (2026-11-13, -17, -19,
-21; `E27-archive.md`); the shell's own crate and Begin calling play done (2026-12-01); **M5
refined** (2026-12-01, M5 T0, decisions 79 to 100); M5 T1a, T1b, T1c1, T1c2, T2a, T2b1, T2b2,
T3a, T3b, T4a, T4b, T5a, T5b, T6a and T6b done (T3 to T6 cut in two, decisions 96 to 113); next
**M5 T7**, M5's closure and E27's (`docs/lanes/client/QUEUE.md`).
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
    animations go on under them, `adventure_tick`, design §4.2; a misreading: the map stands still, decision 116); the dialogs' code is the client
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

**Decisions 84 to 100** (M5 T1 to T3: the tasks' cuts and what their measures found) were moved
verbatim to `E27-archive.md`, "Decisions 84 to 100" (2026-12-03, M5 T4a: the epic past its size
aim); `git grep -n '^88\. ' docs/epics/E27-archive.md` finds one. Those T4 on builds on: 87 and 88
(the replay into play's headless window; a single game's first box passed over, `MCL-STUB-8`), 90
(play's own differences the map-client lane's), 93 and 95 (play's host under a hosted dialog: the
arrow, the hardware cursor, the samples), 99 (play shows the close's redraw before an ending
close).
101. **T4 cut in two** (as recommended, the user at its start): T4a the save mode drawn and
    pressed over play (16 rows over the name's strip and edit, a row's name into the edit, the
    keys, Delete the edit's, the game's panel with no save selected, CLT-Q108 (b), Back, Save's
    name and its overwrite question both ways; exact against `scn-save`'s first ten shots and
    `scn-save-none`'s three; the name confirmed shows the client's notice, `CLT-STUB-17` narrowed
    to the write); T4b the save written (`<name>.GM<n>` by the humans at the begin, CLT-Q169 (b)),
    the free space's check (GENRLTXT 709), GENRLTXT 351, back to play, the name kept for the next
    visit (`scn-save`'s last seven shots, the save loads, `CLT-STUB-17` lifted). Not chosen: T4
    whole.
102. **The save recipes over the client's saves, parked off the map's edge** (the agent's,
    *provisional*, M5's review list; found at T4a's first measure): `scn-save` lists the load's
    three made saves (`scn-load`'s makers) in place of the user's own of a random map, which no
    client's save can name; on the adventure map both save recipes park the pointer at (700, 300)
    as the options' (the runbook's table), since at (790, 300) play's edge scroll (16 pixels)
    scrolls the view under the dialog where the original under the harness does not. Both
    re-recorded under Wine (two runs alike); `scn-save-none`'s `back` masked as `opt-first`'s
    `map`, widened to this run's draws (the town, the hero, the 500 gold of the starting bonus).

The user, 2026-12-03 (M5 T4b's start):

103. **T4b taken whole** (the user; recommended: cut in two, the first save written and its box,
    then the second visit). Not chosen: the cut.
104. **The save's want of room, a failed save and the status bar** (the agent's, *provisional*, M5's
    review list; design §46.3): the client asks no free space (a dependency it has not got): a
    write failing for room gives GENRLTXT 709 over the screen, which stays, after the overwrite
    question where there was one; another failure is told on standard error, the screen closed
    and play going on (the original's failed save shows nothing). The status bar under GENRLTXT
    351's box (the original's full update empties it) and the hint after it with no move are
    play's: masked in `scn-save`'s four map shots, the map-client lane's inbox (decision 90's
    way).

The user, 2026-12-03 (M5 T5's start):

105. **T5 cut in two** (as recommended, the user at its start): T5a the load played (the window:
    a load that keeps the save's humans restored into play, its seed the save's, a load's
    restart; the notice kept for a load whose names change them, `CLT-STUB-13` narrowed; the
    replay: a load's play at the black; `scn-load`'s `load` clip and `map` drawn and measured);
    T5b the comparisons (`scn-load`'s `load` clip and `map` masked as `opt-first`'s `map`,
    re-recorded under Wine, exact). Not chosen: T5 whole.
106. **A clip across play's start; a hot seat's load's names** (the agent's, *provisional*, M5's
    review list; found at T5a's first measure): a `clip-until` for a screen of play's begun on the
    loading screen keeps the shell's frames up to the fade's black, where play goes on with the
    step (its first frame the black's, checked for the screen as the original's check after the
    tick that reached the black): every such clip at the original's frame count and times
    (`scn-load`'s `load` 5 800 to 6 000; `adv-begin`'s, `scn-begin-filter`'s;
    `adv-hotseat-begin`'s `load` and `turn` exact). A hot seat's load that keeps the save's
    humans plays under the screen's names (the original's records take them, CLT-Q160 (a)), a
    restart under them too.

The user, 2026-12-03 (M5 T5b, on its first measure):

107. **The begun games' first box waits on `MCL-STUB-8`** (as recommended): the original's `map`
    of a begun game, and its `load` clip's last frame, show the map's first box (its day-1 timed
    event: Arrogance's in `adv-begin` and `scn-begin-filter`, A Warm and Familiar Place's after
    the cover's OK in `adv-hotseat-begin`), which play does not show yet. The engine's draws are
    masked as measured (*provisional*, M5's review list: `opt-first`'s twelve boxes, the
    unicorn's 6 pixels wider; `adv-begin`'s gold bonus, `CLT-STUB-9`; none for the hot seat,
    whose map lies under its box) and recorded; those lines wait on the stub, as `opt-restart`'s
    `map` does. `scn-load` (a load: no first box) exact. Not chosen: closing the box first in the
    two single games (`press:ok`, the map shot after it, the box masked in the clip).
108. **Move Hero under play's fade, fixed here `cross-lane`** (as recommended): the original
    draws the fade's two frames before the start's selection sets Move Hero (its horseman shown,
    blank once the map is whole), as under a hot seat's first cover (E24 M5 T9b); play's fade
    (built by this lane, decision 89) draws Move Hero enabled (`window::fade_in`), the map-client
    lane told. Not chosen: the map-client lane's inbox, the clips waiting.

The user, 2026-12-03 (M5 T6's start):

109. **T6 cut in two** (the agent proposed three: the lost screen, the won screen, the entry and
    High Scores; the user chose two): T6a the end's path (play's game over to the shell's screens
    after play), the recipes' end facts and the lost screen, exact against `end-lost-week` and
    `end-lost-skip`; T6b the won screen with the engine's score (E10 T10c's `GameState::score`:
    `CLT-STUB-16` not needed, the Grail's + 25 the engine's `ADV-STUB-23`), the entry and High
    Scores, exact against `end-conquest`, `end-score-press` and `end-eleventh`. Not chosen: three
    tasks; the lost and won screens together.
110. **The recipes' end facts; the lost screen's sleep on the frozen clock** (the agent's,
    *provisional*, M5's review list; T6a): the end recipes poke the original's state, which the
    engine's game cannot take, so each names its end in a step of the viewer's alone,
    `over:lost:<x>,<y>` after the last box's OK (the harness passes it over): the replay's play
    passes over the steps from the first poke that is not a setting's (the boxes are the map
    client's, decision 80; an input's step moves the clock, a passed press moves play's pointer
    to the facts' point) and ends there, lost, at the last passed input's time; the fade's map is
    masked as `opt-first`'s `map` (the hero list's bars and the hint bar too). On the harness's
    frozen clock the lost screen's 1.5 s of real-time sleep end at the next reading, which shows
    the end fade's black and takes the clip's first wait (*recorded*: Wine draws nothing while
    the game sleeps, and the harness moves the clock on a step; every 10 ms run since M1 T2);
    the window sleeps its 1.5 s on its own clock. Not chosen: re-recording at 5 ms steps (one
    run of four had no step's lag: not stable).

The user, 2026-12-03 (M5 T6b's start):

111. **T6b taken whole; a hot seat's first box passed over** (the agent proposed two tasks, the
    won screen with its score, then the entry and High Scores; the user chose one): the replay
    passes over a hot seat's first box (its day-1 timed events, `MCL-STUB-8`) after its first
    cover's input as decision 88 a single game's (`h3_client::replay_play`: the first `press:ok`
    that finds no box while at most the covers' inputs were given, one in a hot seat), so
    `end-score-press` plays on to its end facts and `opt-restart-hot` past its first box; lifted
    with `MCL-STUB-8`. Not chosen: waiting for `MCL-STUB-8`; the cut in two.
112. **Play's game over carries the day and the score** (the user's consent, `cross-lane` in
    `h3-map-client`): `End::Over(Over)`, the result, the day (`GameObservation::day`) and the
    screen's player's colour and score (`GameObservation::score`, E10 T10c: the last view's
    human's when scored, else the first scored human in colour order, *provisional*); the
    window's won screen shows them with the setup's difficulty. Not chosen: a request in the
    map-client lane's inbox, the won screen on a placeholder meanwhile.

The agent, M5 T6b:

113. **The won screen as recorded** (*provisional*, M5's review list): clip 35's two parts
    through the start's picture (`Part::Win`, `Part::WinLoop`, `Picture::win`; the loop past its
    ring frame by `h3_smacker::Reader::ring_back`), the ten texts the caller's draws over the back
    buffer (`Op::Texts`); the open at the end fade's black's reading (frame 0, the texts, the
    whole screen); frame 0 decoded again at the first due tick and `hsAnim`'s last frame never
    shown (the loop's rectangles, none yet) in the original's profile alone (CLT-Q31's class:
    fixed in the client's); a key but F4, a press or a release ends it; the entry the layout's
    dialog (`[won.entry]`, its status line's box filled black, *recorded*), its name a hot
    seat's typed one, a single scenario's empty in the original's profile and its colour's name
    in the client's (CLT-Q100 (b): the client has no player name); the fade from the click's
    reading; the row entered as High Scores opens after it (`Scores::enter`, CLT-Q99) and written
    then, `high_score_newest` kept across openings (`Scores::keep`); "Win Scenario" looping
    through the entry and High Scores (no menus' music asked for there); the loop's track
    replayed at each pass in the window; High Scores loads every creature a score can earn; the
    end facts `over:won:<x>,<y>:<days>,<base>,<total>,<difficulty>`, the name and the land the
    game played's. Not chosen: the cheat flag and the percent in the client's scores file.

The user, 2026-12-04 (M5 T7's start):

114. **T7 taken whole, as M4 T6** (the agent proposed three parts: the reviews to the user's
    checkpoint; the fixes, the replay under Wine and the gates; the closure): fresh reviewers by
    area one after another (the system options and Restart; Save and Load in play; the end
    screens), the user's answers, a fixer, every recipe played again, M5 and E27 closed in one
    session. Not chosen: two or three parts; the reviews with the replay first.

The user, 2026-12-04 (M5 T7, at the reviews' end):

115. **M5's review list accepted with the reviewers' changes; every finding fixed in T7** (as
    recommended): items 8, 9, 12 and 15 reworded (12 a fix: the dialog given the host's mouse at
    its open), the others kept with their notes; the reviewers' findings A2 to A7, B1, B3 to B7,
    C1 to C7 fixed or written down here with their tests (design §47).
116. **The map under a hosted dialog: still as the original, a graphics option; the edge scroll
    stopped always** (CLT-Q184, the user's own answer): under the system options, Save's screen
    and their boxes play runs the tick alone in `faithful` (the default and the comparisons'
    setting); the first graphics option keeps the objects' step and the idle redraws going under
    them; the edge scroll and a turn's expiry wait for the close in every setting. Built
    `cross-lane` in `h3-map-view` and `h3-map-client` (A1), with the host giving the dialog its
    mouse at the open (A3, B4) and Save's GENRLTXT 351 shown as play's own box after a whole
    redraw (B2, the agent's reading of the answer); the end boxes' stillness the map-client
    lane's inbox. Design §4.2 and decision 79's "the map's animations go on" corrected. Not
    chosen: the original's stillness in both profiles with no option; the map-client lane's inbox.
117. **Typed keys, the music across Restart, a failed save, the lose screen's wait** (as
    recommended): the replay into play stops at a typed character `h3_sdl::Key` cannot name
    (B1, no silent drop); CLT-Q185 (a): no "MainMenu" at Restart's loading screen, the restart
    path's music read from the executable; CLT-Q186 (a) and CLT-Q187 (a): copied, as built.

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

Decisions 69 and 79 to 102 bind it: the screens play reaches (the system options, Save from play,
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
  effects in play (the map-client lane's inbox; decision 80); the score's formula (the engine's
  since E10 T10c, its Grail's + 25 `ADV-STUB-23`; decisions 81, 109); the step that changes a loaded game's humans (the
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
| T4a | Save's screen over play (decisions 101, 102; §3.1 to §3.6, §45; CLT-Q108 (b)): the scenario screen's save mode (`h3_view::shell::scenario::save`: 16 rows, the name's strip and edit, Save, no flags, the game's panel with no save selected), rows to the name, the keys (the edit's; Up and Down nothing), Delete the edit's, the overwrite question (GENRLTXT 494) both ways, a new name, Back; hosted by play (`h3_client::in_play::save`), the name confirmed the client's notice (`CLT-STUB-17` narrowed to the write); `scn-save` over the made saves, both recipes parked at (700, 300) and re-recorded; exact against `scn-save`'s first ten shots, `scn-save-none` (3 of 3) | done 2026-12-03 |
| T4b | The save written (decisions 103, 104; §3.6, §4.4, §46; CLT-Q169 (b)): play's game recorded by the engine at Save's opening and written as the client's save (`<name>.GM<n>`: the humans at the begin, the original's profile those still playing; the begin's bonuses and handicaps), GENRLTXT 351 over the map, back to play; no room GENRLTXT 709 over the screen (*provisional*); the kept save (`scenario_last_save`) the load mode's and Save's, a save let go when the edited name no longer names it (`sub_57D0B0`); `games-time` and the original's typing in play; `scn-save` 17 of 17 exact (its four map shots masked, the status bar play's), the save loads; `CLT-STUB-17` lifted | done 2026-12-03 |
| T5a | A loaded game played (decisions 82, 105, 106; CLT-Q160 (a), CLT-Q170 (a)): Load Game's load into play through T1's entry (the loading screen and fade as a begin's; `save::Loaded::played_as`: the humans as saved, its seed the save's, a hot seat's names), a load's restart; a load whose names change the humans the notice until the engine's step (`CLT-STUB-13` narrowed); Load from play (T3) into it; the replay's load into play and a clip across play's start; `scn-load` 25 of 25 drawn (the `load` clip at the original's five times, the `map`), the begin recipes' in-play clips and maps drawn (`adv-hotseat-begin`'s `load` and `turn` exact) | done 2026-12-03 |
| T5b | The in-play maps' comparisons (decisions 105, 107, 108): the four recipes masked as measured (the engine's draws, the objects' phases; `adv-begin`'s gold bonus) and recorded under Wine; Move Hero under play's fade (`cross-lane`); `scn-load` 25 of 25 exact; the begins' `load` and `map` wait on `MCL-STUB-8` (the original's first box) | done 2026-12-03 |
| T6a | The end's path and the lost screen (decisions 80, 109, 110; §5.3, §5.4): play's game over lost by the window's players the lost screen (`h3_view::shell::lost`: `LOSEGAME.SMK` at (0, 0) through the start's picture, `UltimateLose` once, the 1.5 s of sleep, a key but F4 or a press ending it, the end's fade, the wait for the music, the main menu); the recipes' end facts (`over:lost:<x>,<y>`); `end-lost-week` and `end-lost-skip` split into a masked `fade` and the `lost` clip, re-recorded under Wine and exact (7 of 7) | done 2026-12-03 |
| T6b | The won screen, its score and the entry (decisions 111 to 113; §5.5, §5.6; CLT-Q99, Q100, Q105): play's game over with the day and the score (`cross-lane`, `play::Over`); `h3_view::shell::won` (clip 35 through `Picture::win`, the loop's ring frame, the ten texts, the entry's dialog, the fade), `Scores::enter`, High Scores with the new row; the end facts `over:won`; a hot seat's first box passed over; `end-conquest`, `end-score-press`, `end-eleventh` masked and recorded, their after-play shots exact | done 2026-12-04 |
| T7 | M5's closure and E27's: fresh reviewers, M5's review list, every recipe played again under Wine, M5 to the archive, the README's and BACKLOG's rows (`shared/`); what stays stubbed named (`CLT-STUB-13` narrowed, `CLT-STUB-9`, `-10`, `-12`; the lines waiting on `MCL-STUB-8`: decision 107, `opt-restart`'s `map`) | after T6b |

**M5's review list** (the agent's calls, *provisional*, for T7; gathered at T7 from the
decisions and the log's marks):

1. (T1a) The names `Over`, `DrawnStart`, `played`, `restarted`; `h3-content` a dependency of
   `h3-map-client` (the ids).
2. (T1a) A timed game's turn starts its whole time again at a load (the journal's elapsed time is
   not in a save).
3. (T1a; T7: told) A drawn starting hero outside the restarted player's offer left to the draw,
   a line on standard error saying so.
4. (T1b) The stub's id 17 (16 kept for the score, then unused: decision 109).
5. (T1b) A timed turn's clock runs under a hosted dialog, its expiry seen once it closed; the
   map's key repeats left on under it; the inputs after a close dropped.
6. (T1b) The composite under a hosted dialog drawn and uploaded whole (the map's partial uploads
   start whole again after it); the arrow drawn at the mouse, or the hardware cursor set to it.
7. (T1b) Save's screen a second element hosted as the system options are (its game `Game` with
   `played`, the shape a load gives back).
8. (T1c1; reworded at T7) The replay's play: seed 0 (`REPLAY_SEED`), the run's settings the
   recipe's registry (`--settings`, since T2b1) at the first play, at each later play the
   settings the last play left (its dialogs and pokes; T7, A6), a poke of a setting's address the
   dialogs' setting, reaching play when a dialog closes (later than the original's poke; every
   recipe's pokes come before a dialog).
9. (T1c1; reworded at T7) The replay's waits: a wait whose timeout is 0 takes the steps at the
   next (at most 8 in a row); play given the recipe's point from its start (`Steps::pointer`,
   since T2a); the keys `h3_sdl::Key` lacks `Key::Other` for hotkeys, a typed one into a hosted
   dialog a stop (decision 117).
10. (T1c2, T4a, T5b; decisions 102, 107) The in-play masks as measured: `opt-first`'s twelve
    boxes (the unicorn's to x 192 before a `load` clip), `adv-begin`'s gold number,
    `scn-save-none`'s `back` widened to its run's draws, none for a hot seat's begun map (under
    its box).
11. (T2a) The shell's music starts with the map's clock, 100 ms after the original's (inaudible
    in the comparisons).
12. (T2b2; changed at T7) The help popup's mouse point kept from every input, a box's
    included, the host's mouse given at the dialog's open (decision 115).
13. (T3b) A restart's play: the loading screen and its fade as a begin's (no menus' music: the
    map's track plays on, CLT-Q185), the next seed the last one's plus one (a replayed load's the
    save's plus one, T7).
14. (T4a; decision 102) The save recipes list the load's three made saves; on the map both park
    the pointer at (700, 300).
15. (T4b; decision 104; reworded at T7) No free-space check: a write failing for room gives
    GENRLTXT 709 over the screen, another failure is told on standard error and play goes on
    (CLT-Q186 (a)); GENRLTXT 351 play's own box after the screen's close and a whole redraw
    (decision 116: the bar emptied, the hint read again at the box's close).
16. (T5a; decision 106) A clip across play's start: the shell's frames to the black, play's from
    it, play's first frame checked for the screen, the clip's limit counted again from the black
    (said in the code at T7); a hot seat's load and its restart under the screen's names.
17. (T6a; decision 110) The end facts (`over:lost:<x>,<y>`, `over:won:…`): play's steps from the
    first poke to them passed over, the fade's map masked; the lost screen's 1.5 s sleep on the
    window's own clock, the replay's a step as the harness's.
18. (T6b; decision 112) The won screen's player and score: the last view's human's when scored,
    else the first scored human in colour order.
19. (T6b; decision 113) The won clip through the start's picture; frame 0 decoded again at the
    first due tick and `hsAnim`'s last frame never shown in the original's profile alone
    (CLT-Q31's class).
20. (T6b; decision 113) The entry: the layout's dialog, its status line's box filled black; a
    single scenario's name empty in the original's profile, its colour's name in the client's
    (CLT-Q100 (b)).
21. (T6b; decision 113) "Win Scenario" looping through the entry and High Scores, its track
    replayed at each pass in the window; High Scores loads every creature a score can earn;
    `high_score_newest` kept across openings; no cheat flag or percent in the scores file.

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
