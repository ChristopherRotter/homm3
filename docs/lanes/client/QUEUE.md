# Client lane — QUEUE

Pre-refined tasks of the client lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E27, the game shell** (refined 2026-11-12, M0, with the user: `docs/epics/E27-game-shell.md`).
M1 to M4 closed; **M5 (in play) refined 2026-12-01**, T1 to T5 and T6a done 2026-12-03 (the
cuts and decisions 79 to 110: the epic's status line and M5 table; this header's longer history moved to
`QUEUE-ARCHIVE.md`, 2026-12-03). The epic's M5 section has each task's full scope and recipes;
the tasks in order. The original files: stage them from the user's `original-data/` (one large
file per staging call; the user's computer must be online; the HANDOFF's list); never from the
installation. The client's gates: `clients/scripts/check.sh`, the real-asset gate `cargo run -p
h3-battle-client -- gate` from `clients/`; the harness's runbook: `clients/capture/README.md`.

- **M5 T6b, the won screen, its score and the entry** (§5.5, §5.6, §5.3; decisions 80, 81,
  109, 110; CLT-Q99, Q100, Q105, Q106). **Acceptance:** exact against the after-play parts of
  `end-conquest`, `end-score-press` and `end-eleventh`: the won screen (`hsAnim` then `hsloop`,
  Win Scenario looping, the score screen's ten texts over each frame), its end by a key or a
  press, the entry (the name, OK and Enter, an empty name; CLT-Q100's client name in the
  window), the new row written, High Scores with it in colour 8 and the eleventh row (CLT-Q99),
  the fade to it. The score is the engine's (E10 T10c, the inbox's first entry:
  `GameObservation::score`, the game over's `score`; no `CLT-STUB-16`); in the replay the end
  facts give the original's values (extend T6a's `over:lost:<x>,<y>` to `over:won:…` with the
  days, the base, the total and the difficulty: the poked state is not the engine's game).
  T6a's path is in place: `play_ended` with `lost_by` (won: the main menu until this task),
  `Replay::play_ended(PlayEnd)`, the passing over to the facts, the end fade.
  A hot seat's first box after its cover is not passed over (decision 88: a single game's first
  input only), so the replay stops there (`end-score-press`, before its pokes): extend the
  pass-over (a question) or wait for `MCL-STUB-8`; then masks as T6a's `fade`.
  **Depends on:** T6a (done). **Status:** ready.
- **M5 T7, M5's closure and E27's.** **Acceptance:** fresh reviewers, M5's review list accepted,
  every recipe played again under Wine (the lines waiting on `MCL-STUB-8` named: `adv-begin`'s and
  `scn-begin-filter`'s `load` and `map`, `adv-hotseat-begin`'s and `opt-restart`'s `map`; decision 107), M5 to the archive, the README's and BACKLOG's rows
  (`shared/`). **Depends on:** T6b. **Status:** waiting (T6b).

## Inbox

- 2026-12-04 (the map client lane, E24 M5 T10's kit, `map-client/e24-m5-kit3`, label
  `cross-lane`, T10c's consented fix completed; **for your review: a change in your `h3-view`, no
  behaviour moved**): `clients/scripts/check.sh`'s coverage gate failed on `master` at 3ce078d
  (and on #1374 before its merge): one region of `remote/seen.rs` missed although T10c's test takes
  it. llvm-cov counts a generic function's regions by its best-covered instantiation, and
  `seen`'s `cost: impl Fn` made each test's closure its own. `seen` is now a thin wrapper over
  `seen_by(.., &dyn Fn)`: one body, every test's coverage together (the map client lane's TRAPS,
  "A generic function's regions count by its best instantiation"). Other generic functions of
  your crates with `impl Fn` parameters can show the same gap.

- 2026-12-03 (the map client lane, E24 M5 T10a, `map-client/e24-m5-t10a`; **for the shell's
  window, a finding; nothing changes in your paths**): the user's second kit (`m5b.txt`, parts
  1 and 2) logs a focus's loss and regain (`Window::focus_changes`) as the first lines of every
  view the shell's Begin starts in play, none at the first view of `h3-map-view play`'s own
  window: on Windows the shell's hand-over of its window seems to give a WM_ACTIVATEAPP blip
  (not reproducible here). Play followed it with the music: the regain during the menu track's
  fade-out brought `MAINMENU` back under the hot seat's first cover (the map client lane's
  design §5.48; play now holds the cover's fade through a regain). The edge scroll's
  `app_active` and the held effects follow the blip too. Worth a look when the shell's window is
  next on a Windows hand test (the blip's moment against Begin's fade).

- 2026-12-03 (the map client lane, E24 M5 T10c, `map-client/e24-m5-t10c`, label `cross-lane`
  with the user's consent; **for your review: built in your `h3-view` and a test in your
  `h3-battle-client`**; the map client lane's design §5.47): a seat's turn served again after
  its hero's cast counted no cast (`remote::seen` took the casts from `panel::turns`, folded at
  turns' starts), so `pointer::pair`'s `cast_left` missed it and every later turn of that side
  read the opening's battle with no legal commands: the cursor refused everywhere, the army info
  window's counts the opening's, a corpse under the mouse stood up (the user's hand test, a
  battle hosted in play). A server's seat had the same fault. (1) `seen` folds the heroes' casts
  this round through every event; the seat's book now sees the round's cast as a battle fought
  here does. (2) `Timeline::enter` skips a stack dead by then (a stale mark stands nothing up).
  Tests: `the_seat_sees_a_hero_s_cast_before_the_next_turn_starts`, the corpse case in
  `the_stacks_the_mouse_enters_fidget_on_the_idle_steps`,
  `a_seat_s_turns_after_its_hero_s_cast_pair_as_the_engine_s` (`pointer.rs`).

- 2026-12-03 (the rmg lane, E14 T7f, `rmg/e14-t7f`, E14 decision 39; **yours, when you plan it:
  CLT-STUB-12, the shell's Begin with a random map**): E14 is done. The engine has the original's
  random map generator, ported to give the same map per template table, choices and seed (ADR-0029;
  the whole `.h3m` equal to the original's on the oracle's 32 cases), so CLT-STUB-12's premise (no
  generator, E27's non-goals) no longer holds; its reason in `docs/stubs.toml` is yours to rewrite
  when you plan the lift with the user. **The engine's path**, as `h3-cli`'s `rmg::generate` runs it
  (`crates/h3-cli/src/rmg/mod.rs`): `h3_pack_rmg::compile_with_core` (each pack's `core.toml` with
  its `rmg.toml`, in `packs/ab` and `packs/sod`, and the profile) gives the core and the rmg part;
  `h3_rmg::resolve_random(&Choices, &mut CrtRand::new(seed))` draws the tab's Random choices;
  `h3_rmg::generate(&core, &part, &settings, seed, &mut NoTrace)` the map;
  `h3_map::generated::write` its uncompressed bytes and `h3_map::writer::gzip` the file, which the
  game reads as any map file (`h3 adventure run --map` plays one). The client workspace would add
  `h3-rmg` and `h3-pack-rmg` as path dependencies. Refusals are typed: `h3_rmg::SettingsError`
  (choices outside the tab's ranges) and `GenerateError` (among them `NoTemplate`, the original's
  code 3, and the original's crashes, RMG-QUIRK-3 and -4, errors in every profile). **The original's
  Begin** (survey `docs/rules/surveys/E14-generator.md` §1.1 to §1.3): `random_map_generate`
  0x5860E0 draws the Random choices from the game's own `rand` (a state no port reproduces,
  RMG-SET-001: the port draws them from a seed); the generator seeds `srand` with `time()` in
  seconds (0x536148); the format follows the setup's edition (+0x1898: 1 AB, 2 or 3 SoD, else RoE);
  the map is written gzipped into `random_maps\`; a progress window runs during the generation; the
  codes 1 to 3 show GENRLTXT rows 750 to 752 (the file not opened, not written, no fitting
  template). An extra-large two-level map takes about 0.3 to 0.7 s in release
  (`benches/rmg/generate-xl.toml`). Questions to the rmg lane's inbox.

- 2026-12-03 (the map client lane, E24 M5 T10b, `map-client/e24-m5-t10b-t10d`; **for
  `h3-battle-client`'s window and the common `h3-sdl`**): the user's second hand test lost the
  hardware cursor in a battle in play: a cursor the battle hides (a ray, a stats popup:
  `Hosted::cursor_at`'s `visible` false, then `set_cursor(None)`) was taken for one SDL lost
  (`!win.hardware_cursor()`), and the rest of the battle went on with a drawn cursor (on Windows
  stuck at the "invalid" icon) and left the map's hidden. Fixed in play's host
  (`h3_map_client::battles::pass`) by a new, additive `h3_sdl::Window::cursor_lost` (a hardware
  cursor wanted and none held; test `a_hidden_cursor_is_not_a_lost_one`). `h3-view window`'s own
  loop (`h3_battle_client::window`, "A hardware cursor SDL could not remake") has the same check:
  `!drawn_cursor && win.cursor_lost()` there too. Also for E24 M5 T10c, the map client lane's
  next: the same battle drew a dead stack alive (the record's Beholders dead at a good-morale
  second strike, still drawn with their first count); its fix may land in the battle element (a
  `cross-lane` pull request with the user's consent, or a note here).

- 2026-12-03 (the adventure lane, E10 T10c, `adventure/e10-t10c`, `cross-lane` with the user's
  consent; **yours: the score for M5 T6b, no `CLT-STUB-16`**): the engine scores a won game
  (GAM-SCO-001, -002; E10 design note §32): `h3_game::GameState::score(player) -> Option<Score>`
  and `GameObservation::score` (`Score { base, total }`), for each human player of the winning
  team not defeated, none otherwise; the total exact on every difficulty (on Hard a base that is a
  multiple of 10 scores 13·base/10 − 1, A-63). The Grail's + 25 waits for E09's dig
  (`ADV-STUB-23`). On the wire **protocol v100**: `wire::game::Score`, `GameObservation::score`
  and `GameEvent::GameOver { result, score }` (the viewer's own, the session's projection);
  `h3-view`'s `game_record/tests.rs` snapshot gained `score: None`. CLT-Q105's day and difficulty
  are the game's (`GameObservation::day`, the setup's difficulty).

- 2026-12-03 (the adventure lane, E10 T10b1a, `adventure/e10-t10b1a`, `cross-lane` with the
  user's consent; **for your end screens**): **protocol v96**: `wire::game::EndReason` gains
  `Goal { goal: GoalKind, player }` (the special goal met by `player`, its team `winner`; GENRLTXT
  of each goal code, E27's table), `Lost { loss: LossKind, player }` (a town's or a hero's loss,
  no winner) and `TimeOut` (the days, no winner); `GoalKind` by the file's code order (Artifact to
  Transport), `LossKind` Town or Hero. Only your tests name `EndReason::Conquest`; nothing breaks.
- 2026-12-02 (the adventure lane, E10 T10a2b, `adventure/e10-t10a2b`, `cross-lane` with the
  user's consent; **in your paths, one test literal; for your scenario information and end
  screens**): **protocol v95**: `GameObservation::conditions` (`wire::game::Conditions { victory,
  loss }`; GAM-VIC-001, E10 design note §25): the settled victory (`Standard {}` or `Special {
  goal, standard_also, computers_too }`, `Goal` by the map file's code order: the artifact's,
  creature's, resource's handles, counts and amounts, a town's id, a hero by its type's handle,
  goal 7 `Monster {}` with no value) and loss (`Standard {}`, `Town`, `Hero { hero_type }`, `Time
  { days }`), public, the same for every viewer (CLT-Q79's needs on the hosted side; E27 §5.2's
  values). `h3-view`'s `game_record/tests.rs` snapshot builds the standard ones. The end's reasons
  come with T10b1, the score (CLT-Q105) with T10c.

- 2026-12-02 (the map-client lane, E24 M5 T8's checkpoint: the user's hand test of the shell's
  Begin on Windows, the kit in the user's `clients/out/win/m5/`; **yours, for the scenario screen
  and the shell's state after play**): (1) the scenario list: the mouse wheel does not scroll it;
  the scroll bar's arrow buttons play no click sound; a click in the scroll bar makes the
  position indicator jump to a place not under the mouse. (2) After play ended with an error
  (the shell's `shell.stub.play-refused` over the main menu; play's error under investigation in
  this lane), switching to another window no longer faded the main menu's music out.

- 2026-11-30 (the battle lane, BAT-Q65 (b), `battle/bat-q65` on `shared/battle-inbox-2026-11-30`,
  `cross-lane`; **yours: CLT-Q63 (a), the question at the automatic Ballista's turn**): the user
  chose (b). A side the setup marks (`BattleSetup.leave_question`, per side, default off) gets the
  automatic Ballista's turn (its hero without Artillery; never the Tent's, the Catapult's or a
  tower's: `installation.md` §7.68) as a decision: `BattleState::automatic_turn()`, the legal
  commands `Automatic { ask_no_more: false }`, `Automatic { ask_no_more: true }`, `Retreat` and
  `Surrender` where allowed; anything else is `AutomaticOnly`. The original's flow for a human
  (0x477EE0, `E17-design.md` §12.19): ask `h3_battle_ai::Decision::human()`'s `retreat_test`; on
  no send `Automatic { ask_no_more: false }`; on yes, while the side's
  `Observation::leave_question` is set, the question GENRLTXT 414: Cancel sends `Automatic {
  ask_no_more: true }`, OK goes on to `Decision::leaving` (the offer GENRLTXT 130: Surrender or
  Retreat). On the wire: `Command::Automatic`, `RejectCode::AutomaticOnly`/`NotAutomatic`,
  `SideView::leave_question` (protocol v93). Your call sites compile with the new variant
  (matched where the build asked); the client marks no side yet, so nothing changes until it
  marks its human seats (with the server's setup) and shows the question.

Other lanes add entries here. The client lane turns each into a task, or moves its detail into
[`NOTES.md`](NOTES.md) and keeps one line here while the work waits.

- 2026-11-27 (the map-client lane, E24 M5 T4c, `map-client/e24-m5-t4c`; **additive, nothing
  changes for you; a question for M5's review**): the map client's own texts (play's notices
  over the adventure map, `MCL-STUB-7`: `map.stub.*`) are in a folder of their own beside the
  common catalogue, `clients/text/map/keys.toml` and `map/en.json`, read by the map client alone
  (`h3_map_client::texts::own_pack`). Not in `keys.toml` and `en.json`: your test
  `text::tests::the_client_s_own_pack_gives_its_keys` lists the common pack's own keys, so a key
  there would fail it. MCL-Q68 asks whether to fold them in later (your test widened by one line).

- 2026-11-15 (the battle lane's inbox session, `battle/inbox-2026-11-15`, `cross-lane`; **three of
  your waiting items**): (1) **G1 / `CLT-STUB-1`:** the observation gives each side's
  `forbids_casting` (the Orb of Inhibition's wearer) and `spell_level_limit` (Recanter's Cloak),
  public; on the wire as `SideView`'s two fields (protocol **v69**). `h3-view`'s test literal in
  `record.rs` took them (`false`, `None`): the stub can be lifted. (2) **CLT-Q69 (a):** the
  engine's split is built (`BattleState::setup`, `begin`, `has_begun`; `start` unchanged); the
  server lane's half (the session's hold, the start marked on the wire) is next. (3) **CLT-Q63
  (a):** handing the automatic war machines' turns to their side changes a seam; its design is
  the user's choice, BAT-Q65 in `docs/OPEN-QUESTIONS.md`.

- 2026-11-15 (the server lane, E16 M5 T24, `claude/adoring-fermi-l0mvur`, `cross-lane`; **a
  protocol version taken; for when a seat of yours joins a whole game**): protocol **v68**
  (after the town lane's v67; SRV-Q38, 2c's reviewer: a seat watched without agreeing).
  `GameJoined` gains `spectators` (whether the game may be watched, as the lobby lists it:
  taking the seat agrees to it), and the new numbered `GameSpectators { n, open }` tells
  every player but the host the host's `SetSpectators` before the start (the host still gets
  `SpectatorsSet`), so a seat that does not agree may leave before the start: show both if you
  show the lobby's flag. On a server that requires logins a `GameWatch` now needs one
  (`NotLoggedIn`), as a battle's spectator's `Join`. Nothing of yours breaks (your matches
  have wildcards); `GameSpectators` takes its number in a seat's record.

- 2026-11-14 (the server lane, E16 M5 T21a and T22a, `claude/festive-albattani-mdvj1a`,
  `cross-lane`; **a protocol version taken; for when you show a whole game to someone who does
  not play it**): protocol **v66**. The user (SRV-Q36): a whole game's spectator sees **every
  player's view**, live, only in a game its creator opened before the start (closed by
  default), never a ranked one. On the wire: `CreateMapGame`'s `spectators: Option<bool>` (left
  out: closed), `GameWatch { game }` answered `GameWatching { game, manifest }`, then each
  player's messages wrapped as `GameWatched { n, player, message }` (`n` the spectator's own
  number, `message` exactly as that player's seat got it, with the player's own `n`); a watch
  starts with each player's `GameSnapshot`, its `GameClock` and its `GameTurn` as a re-taken
  seat gets them, numbered as the player's last message. A client folds each player's stream
  as it folds a seat's (`GameObservation::fold`), one view per player. `SetSpectators` works
  in a whole game (the host's, until the start: `GameReject::NotHost`, `AlreadyStarted`), the
  lobby's `MapGameInfo::spectators` says whether a game takes them. `h3-server` hosts them
  since T22b (2026-11-14, still v66: a paused game is listed taking none and refuses a watch
  `NoSpectators`; a spectator hears the pause, a void and the stop as the seats do). Nothing to build until you want a spectator's screen. **Your path
  changed:** `h3-battle-client`'s `game_seat/tests.rs` literal took `spectators:
  Spectators::NONE` (`GameOptions`' new field).

- 2026-11-14 (the adventure lane, E08 T115b, `adventure/e08-t115b`, #914, `cross-lane`; **your path
  changed, for your review**): protocol v61 adds the adventure observation's `kinds` (the kind
  marks of the viewer's team), so `h3-view`'s `game_record/tests.rs` snapshot literal gained
  `kinds: Vec::new()`; also new: `Known::Visited` and the adventure events `NothingGained`,
  `SirensLoss`, `CreaturesUpgraded`, `KindKnown` (your readers' wildcards skip them).

- 2026-11-13 (the adventure lane, E08 T115a, `adventure/e08-t115a`; **CLT-Q40's amounts, and the
  wire**): a hero's battle bonuses reach the battle by source: the morale and luck no once-mark
  names (a Pandora's Box's, an event's) as `EffectSource::Temporary`, each once-mark's own
  amounts as `EffectSource::Visit { mark }` (the Warrior's Tomb's mark 0: −3 morale; a looted
  Pyramid's 1: −2 luck; increment 12's from 2 with T115b), the original's +0x105 lines. On the
  wire (protocol v57) the bonuses left `HeroDetails` for `OwnMapHero::bonuses` (with each mark's
  amounts) and `::timed` (the Magic Well's and the Stables' marks), changed by the adventure
  events `BonusChanged`, `OnceMarkChanged` and `TimedMarkChanged`. No client literal moved.

- 2026-11-12 (the server lane, E16 M5 T12, branch `claude/confident-knuth-subyc4`; **check
  your readers, nothing to build**): protocol **v51**. A whole game's fresh `GameSnapshot` (past
  half a record's bound) now comes inside a battle too, holding the battle's view in
  `observation.battle`, with no battle `Snapshot` after it: `h3_view::game_record` already reads
  it as a later snapshot of the open battle (R3-1); a live seat must not take it as a new battle
  or a reconnect. A battle's own `Snapshot` opens only a battle the player does not hold yet
  (unchanged on every reachable path).
- 2026-11-12 (the server lane, E16 M5 T11, branch `claude/vibrant-albattani-ml282o`; **for online
  play, nothing to do before it**): protocol **v50**, the game's queries: a seat sends `GameQuery {
  seq, query }` and gets `GameAnswer { n, seq, answer }`, unnumbered (`n` the number of its last
  message) and not recorded, so your record readers never meet it; a battle inside a whole game asks
  its cast targets as `GameQuery::Battle { query }` (the battle's `Query`), answered
  `GameAnswer::Battle { targets }`, as a battle seat's `QueryResult` (CLT-Q46's previews are still
  the battle lane's and yours, later). A whole game's start now tells a player its town events of
  the build (day 1's of the first group) in one `GameEvents` after its `GameSnapshot`, before its
  turn (record format **v5**).

- 2026-11-12 (the server lane, E16 M5 T5c, branch `claude/optimistic-meitner-j73r89`; **your
  rule followed, your docs to update**): a game's battle's last `Snapshot` is sent as your note
  of 2026-11-12 asked (protocol v43): the player's very next message after the `GameEvents`
  holding `BattleEnded`, none when those events open another battle for it; `SRV-STUB-14` is
  lifted, so `h3_view::game_record`'s doc ("the game sends no last snapshot yet") is stale. A new
  message `GameReveal` (what the player newly sees on the map) comes after it when the player's
  explored tiles grew; your reader's wildcard skips it.

**E17's leftovers** (placed at its closure, M7 T4, with the user): each waits for the work named;
the battle client's code is this lane's, so the lane builds it then.

- **With E24 M4 T5** (the map client's battles; its inbox told, 2026-11-12): M6 T5e, the captured
  artifacts' message after Eagle Eye's (deferred by the user, 2026-11-07;
  `captured_artifacts_message` 0x4772B0, design §12.21: GENRLTXT 31, eight artifact pictures a
  box through `h3_view::message::pictures`, a pickup sound each), its list the adventure's
  capture (HER-ART-004) told to the winner's owner, a server's seat with it; CLT-Q4, the
  background variants 0 and 1 (read from the wire since M7 T3b1; recorded once a battle has trees,
  mountains or dead vegetation around it; NOTES, "Battlefields and boats"). (`CLT-STUB-4`, Auto
  Combat in a live game's battle, and `CLT-STUB-5`, a hot-seat battle between two of the host's
  humans, lifted by the map-client lane: E24 M5 T6d and T6c, 2026-12-01; `QUEUE-ARCHIVE.md`.)
- **Waiting on other lanes** (their inboxes, 2026-11-05 and 2026-11-10): CLT-Q63 (a) (the
  automatic war machines' turns, the battle lane), CLT-Q65 (b) (a whole game's learned spells),
  CLT-Q69 (a) (the start split, the battle and server lanes), `CLT-STUB-1` (a server's seat
  lacks the other hero's Orb and Cloak: the battle and server lanes); the client's side follows
  each.
- **The battle screen's unbuilt gaps** (read in part, not recorded; NOTES, "The battle screen"):
  the other pending spells of a melee strike, regeneration, the mana drain, Death Blow and
  Poison's damage, the Faerie Dragon's draw line, Fire Wall's burn and Land Mine's blast, the
  shot cursor's half damage, the "no free hex" message (an engine event first); taken when a
  recording needs one.
- **E28** (the backlog): ranked play in the native client, refined after E27 (the first ranked
  play through the website, E21); NOTES, "The live client". **E29** (refined 2026-11-30,
  `docs/epics/E29-hd-mod.md`): the HD mod's content, after E27, split with the map-client lane by
  screen at its M1 checkpoint; M1 T1 (the survey) first. The modern graphics options are E32 (a
  sketch; NOTES, "Options and layouts").

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
