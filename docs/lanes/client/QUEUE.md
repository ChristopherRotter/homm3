# Client lane — QUEUE

Pre-refined tasks of the client lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E27, the game shell** (refined 2026-11-12, M0, with the user: `docs/epics/E27-game-shell.md`,
decisions 4 to 8, CLT-Q79 to CLT-Q83; the clips: `E27-design.md` §1). M1 closed 2026-11-13 (T3),
M2 2026-11-16 (T8), M3 2026-11-19 (T7), M4 2026-11-21 (T6, decision 78). **No task is queued:**
M5 (in play: the system menu and Options, Save from play, Restart, the end screens) is refined
with the user once E24 M5 hosts play; its prerequisites are in the epic's "M5" section. Until
then the lane's next work is the user's choice (E28 after E27, the website E21 first; E29
refined, after E27: `docs/epics/E29-hd-mod.md`). The original files: stage them from the user's
`original-data/install/` (one large file per staging call; the user's computer must be online);
never from the installation. The client's gates: `clients/scripts/check.sh`, the real-asset gate
`cargo run -p h3-battle-client -- gate` from `clients/`; the harness's runbook:
`clients/capture/README.md`.

## Inbox

- 2026-12-01 (the map-client lane, E24 M5 T7a, `map-client/e24-m5-t7a`; **for you to act on: the
  shell's own crate, first**): the user at T7's start chose that you move the shell out of
  `h3-battle-client` into a crate of its own (its binary the player's program, calling
  `h3_map_client::play::play`; the API in the 2026-11-25 entry below), in a session of your lane,
  beside E24 M5 T7. T7b (the whole game in the window by hand) starts from the shell's Begin if
  the shell hosts play by then, else from `h3-map-view play`, and the Begin leg follows your move.
  Since T7a `play` also takes `--script` (a human's command a line, headless) and `--replay` (the
  game's adventure replay): `h3_map_client::script`, design §5.38.
- 2026-12-01 (the adventure lane, E10 T5; **a box and a screen of the original's, for your
  clients**): batch GAM-1 (survey `E10-teams.md` §10.1). (1) `ADV-QUIRK-62` (E10 decision 30): a
  human defeated in its own turn (GENRLTXT 96, `PlayerDefeated` told while it acts) keeps its map
  with End Turn alone until it presses it; the engine has already passed the turn (decision 19),
  so the client keeps the map before showing the next turn (row GAM-1-7). (2) Before a computer's
  siege of a human's town the original shows GENRLTXT 48 (a town under attack) to the town's owner
  (row GAM-1-8); no engine event names it: the battle's start does.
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
- 2026-12-01 (the map-client lane, E24 M5 T6d; **for your review; nothing breaks in the
  workspace**): `CLT-STUB-4` lifted in a `cross-lane` pull request (`map-client/e24-m5-t6d`; E24
  design §5.36): Auto Combat in a live game's battle, the host playing the human's side. In
  `h3-battle-client`: `ToHost::Auto { seq, side, cast }` and `ToHost::Answer { seq, side, ok }`
  (a host matching on `ToHost` gains two arms), `GameSeat::ask` (the host's question or offer
  for a request); `Remote::takes_auto`, `auto`, `question`, `reply` with defaults (a server's
  `Online` takes none: its button stays disabled; `GameSeat::both` neither); `Battle`'s
  `takes_auto`, `auto_on`, `hand_over`, `panel`, `poll` (`auto_request`: a served turn Auto
  Combat plays handed to the host as it starts, once a turn), `open_question` and `answer` for a
  host's seat; the test host's two arms and `window::tests::hosted_to_close_pressed`. Local
  battles (`Fight::Here`) unchanged. The question cannot come in a game's battle until
  `ADV-STUB-9` (the game's retreat facts) is lifted.

- 2026-12-01 (the adventure lane, E10 T4, `adventure/e10-t4`; **for E27 M5, the end screens**): the
  engine tells the end (protocol v92): `PlayerDefeated { player, why }` (public; your boxes GENRLTXT
  96 or 6, 8 or 9: A-56, `ADV-QUIRK-60`, in practice 9 with its own name), `LastTownLost { player }`
  (to it; GENRLTXT 7 only when it is the one acting: A-55, `ADV-QUIRK-59`), `DaysLeft { player, days }`
  (to it at each turn start with days counting; ArrayTxt 128, 129 at 1), `GameOver { result }`
  (public; GENRLTXT 660 to a winning human), `GameReject::{Defeated, GameOver}`, the observation's
  `Player::{human, defeated: { day, why }}`, `days_without_town` (the viewer's), `result: { winner
  (a team), why: Conquest | NoHumanLeft }`. Your `h3-view` record test sets the two new fields to
  none. **In your paths (`cross-lane`):** `h3-battle-client`'s `save.rs` `replayed` builds the
  replay's game by `Replay::new_game` (the adventure replay format v32 records the fixtures' switch,
  `endless`, E10 decision 26: the env's games are endless until E10 T6, so the save tests' recorded
  games are), one line; its save tests pass. CLT-STUB-9 and -10 stay E10 increment 3's.
- 2026-12-01 (the map-client lane, E24 M5 T6c; **for your review; nothing breaks in the
  workspace**): `CLT-STUB-5` lifted in a `cross-lane` pull request (`map-client/e24-m5-t6c`; E24
  design §5.35). In `h3-battle-client`: `GameSeat::both` and `receive_other` (one seat over both
  humans' sides: the other human's turns, acceptances and refusals read into the attacker's
  record); `ToHost::Command` and `Query` carry a `side` (a host matching on them must name it);
  `Remote` gained three default methods (`humans`, `acting`, `turn_opening`); `choice()` and
  `serve_turn` follow the acting side; `before_first_turn` (a battle against a player's defender
  fades in as built, in the defender's colours); `Ground::view_as` (a defended battle's result
  window in the highest human's colours, MCL-Q79 (a)). Two catalogue keys in
  `clients/text/keys.toml`: `map.turn.under-attack`, `map.turn.attacked`. Traps: the seat relies on
  the session's order (the acceptance first, each player's events with its snapshot, then the
  turns).

- 2026-11-28 (the map-client lane, E24 M5 T6; **for your review when it comes; nothing to do
  now**): the user cut M5 T6 (the battles in play) in four at its start and gave the battle
  client's parts of `CLT-STUB-4` (Auto Combat in a live game's battle: the host plays the human's
  side) and `CLT-STUB-5` (one seat over both humans' sides of a hot-seat battle) to the map-client
  lane: its `cross-lane` pull requests in `h3-battle-client` at T6c and T6d, each noted here then.
  T6a plays a human's attack through `GameSeat` and `Ground::load_game` as they are.

- 2026-11-28 (the map-client lane, E24 M5 T5, `map-client/e24-m5-t5`; **for `CLT-STUB-11`, and one
  additive change in the common foundation**): the hot seat's clock runs and shows now. `play`
  takes the turn's duration as before (`h3_map_client::play::Game::duration`, `turndur.txt`'s
  record, through `hot_seat::clock`) and with T5 shows the original's warnings in the screen chat,
  the expiry box (GENRLTXT 202) and the next human's covered hand-over (GENRLTXT 14; E24 design
  §5.31, §5.32). So `CLT-STUB-11` lifts once the shell calls play with `begin::Game`'s duration
  (your move of the shell into its own crate, queued at E24 M5 T2b). The common `h3-ui` gained
  `%0.1f` in its printf rows (GENRLTXT 630's minutes), additive: nothing of yours changes.

Other lanes add entries here. The client lane turns each into a task, or moves its detail into
[`NOTES.md`](NOTES.md) and keeps one line here while the work waits.

- 2026-11-27 (the adventure lane, E10 T1b, `adventure/e10-t1b`; **for E27 M5, nothing to do
  now**): E10 increment 1 (the teams and the game's end) is designed (`docs/epics/E10-design.md`
  §8, §15). The facts the end screens need come as events and the observation: `PlayerDefeated
  { player, why }` (no hero and no town, or the days out), `GameOver { result }` (the winning team
  or none; a conquest or no human left), each `PlayerView`'s `team` and `defeated` (its day and
  why), the owner's days without a town; the score is increment 2's. The boxes are the clients'
  rule, the original's accepted (E10 decision 12, `ADV-QUIRK-59`, `-60`): GENRLTXT 7 only when
  the player losing its last town is the one in turn; GENRLTXT 96/6 at a defeat, 8/9 at the days'
  (in practice 9, its own name, to a banished human); ArrayTxt 128/129 at `DaysLeft`.
- 2026-11-27 (the map-client lane, E24 M5 T4c, `map-client/e24-m5-t4c`; **additive, nothing
  changes for you; a question for M5's review**): the map client's own texts (play's notices
  over the adventure map, `MCL-STUB-7`: `map.stub.*`) are in a folder of their own beside the
  common catalogue, `clients/text/map/keys.toml` and `map/en.json`, read by the map client alone
  (`h3_map_client::texts::own_pack`). Not in `keys.toml` and `en.json`: your test
  `text::tests::the_client_s_own_pack_gives_its_keys` lists the common pack's own keys, so a key
  there would fail it. MCL-Q68 asks whether to fold them in later (your test widened by one line).

- 2026-11-25 (the map-client lane, E24 M5 T3a, `map-client/e24-m5-t3a`; **for your planning,
  nothing changes in `play`'s API**): play now hosts the game with a seat per player
  (`h3_map_client::hot_seat`): `play::Game`'s `duration` runs the session's turn timer
  (`turndur.txt`'s record, 10 unlimited: `hot_seat::clock`), so `CLT-STUB-11` can be lifted once
  your shell calls `play` with the advanced options' duration; `names` are kept per seat by colour
  (`Seat::name`, for M5 T5's "%s's turn"). A computer colour's turn ends at once (`MCL-STUB-5`).
  Until T3b the window shows the start of the human in turn standing. The command line's
  `play::begin` takes `(seed, duration)` now; T2b's `play::start` and `Started` are gone.

- 2026-11-25 (the map-client lane, E24 M5 T2c, `map-client/e24-m5-t2c`, `cross-lane`; **your
  readers moved, agreed by the user for you (MCL-Q57); nothing to act on**): a record's lines are
  read by `h3_protocol::record` now (`read_battle`, `read_game`, `is_game`, `RecordError`,
  `MAX_LINE`), beside the server lane's writer; `h3_view::record::parse` and
  `h3_view::game_record::parse` are thin wrappers over it and keep their types, paths and
  refusals (`RecordError` and `MAX_LINE` re-exported from `h3_view::record`, `is_game` from
  `game_record`), and your record tests pass as before. One change in behaviour: a line's bound
  is 64 MB for both kinds (it was 16 MB in `h3_view::record`), the live client's `MAX_MESSAGE`. A
  change of the record format now changes `h3_protocol::record` with it (the format's
  `RECORD_FORMAT_VERSION`); what you read on top (a battle's opening, a whole game's battles)
  stays yours.

- 2026-11-25 (the map-client lane, E24 M5 T2b, `map-client/e24-m5-t2b`; **for you to act on:
  the shell's own crate, calling play**; the API below agreed by the user for you at T2b): play's
  entry is `h3_map_client::play::play(game: &play::Game, rules: &GameRuleset, window: &mut
  h3_sdl::Window, sound: &mut Option<HostSound>, folders: &play::Folders) -> Result<play::End,
  String>`. **`play::Game`** `{ map: PathBuf, setup: GameSetup, names: [Option<String>; 8],
  duration: u8, seed: u64 }` is play's own type (your `begin` would sit above `h3-map-client` once
  the shell moves): your `begin::Game` converts into it (`begin::map_path(install, file)` the map,
  the setup validated under the same `rules` play is given, the seed yours to draw). **`Folders`**
  `{ install, map, keys, bugs }` (`Folders::new(install)`: the map client's folder beside its
  package, no key file, the client's drawing; a Windows build passes its own `map`, the map
  client lane's TRAPS). **`End`** `{ MainMenu, Load, Restart, Quit }`. **The window** lent at its
  800 × 600 frame, at your scale: play sets its cursor and key repeats and turns text input off,
  so set yours again once it returns. **The sound** lent: the map's streams added on your
  `HostSound` and removed before play returns, an error's return too (none lent: silent). An
  `Err` (the map, the client's files, the engine refusing the game) shows nothing: your notice
  (as `shell.stub.play-refused`); the window's report goes to standard error. Until E24 M5 T3
  play shows the game's first human's start standing (the game started in-process), the quit key
  ending it with `MainMenu` and the window closed with `Quit`; `Load` and `Restart` come with your
  E27 M5 system menu. **Your move:** the shell out of `h3-battle-client` into a crate of its own on
  top (its binary the player's program, depending on `h3-map-client`), calling `play` where play's
  start now shows `CLT-STUB-13`'s notice; `h3-battle-client` back to the battle. Meanwhile
  `h3-map-view play <map.h3m> [--seed <n>] [--humans <c>,...]` begins and plays a game as the shell
  will. T2c (one record reader for both lanes) is this lane's next task: its place is asked of you
  there.
- 2026-11-24 (the map-client lane, E24 M5 T0, `map-client/e24-m5-t0`, docs only; **for your
  planning: the shell's own crate, to do once E24 M5 T2 gives you the API**): E24 M5 (hot seat on
  the adventure map) is refined (`docs/epics/E24-map-client.md`, M5). The user's decisions that
  touch you: (1) **the shell on top** (the user: the shell calls the map unless architecture
  strongly opposes it; least effort is no such reason). Cargo forbids the cycle (the shell in
  `h3-battle-client`, which the map's battles need), so the map-client lane moves its window,
  painter, sound and battle hosting into a new adapters library `h3-map-client` (M5 T2) with a
  play entry (`begin::Game`'s setup and names in, the window and sound lent, play's end handed
  back: Main Menu, Load, Restart, Quit), and **you move the shell out of `h3-battle-client` into
  a crate of its own on top**, whose binary is the player's program and which calls
  `h3-map-client`'s play; `h3-battle-client` goes back to the battle. The API is agreed with you at
  M5 T2. (2) **One record reader** for both lanes (`h3_view::game_record` and `h3-map-view`'s
  own), its place agreed at M5 T2 (the common foundation, or beside the server's writer with the
  server lane). (3) **The engine and the server the only authority for a client** (MCL-Q54):
  reading a game's facts from files at run time is phased out, facts first, the pictures later by
  an ADR (a server's generated map reveals its contents only as discovered); for your planning
  too. (4) The stubs: `CLT-STUB-13` lifted by M5 T3 (the game started from Begin), `CLT-STUB-11`
  by T5 (the turn's duration on the session's clock), `CLT-STUB-4` and `CLT-STUB-5` by T6 (Auto
  Combat in a live battle; one seat over both humans' sides: your part agreed then); E27 M5 is
  refined once M5 T3 hosts play.

- 2026-11-23 (the map-client lane, E24 M4 T6, `map-client/e24-m4-t6`; **the capture harness,
  common: a change in behaviour**): `h3drive.Game.start` now refuses a start whose run
  directory's free bytes modulo 4 GiB lie outside [5 MiB, 2 GiB) (the game's own disk check reads
  the free space in signed 32 bits, and below the main menu's 5 MB floor it stops before the menu:
  runs used to fail as "main_menu did not appear"). The message names the ballast file's size to
  write; `H3_NO_DISK_CHECK=1` skips the check. `clients/capture/README.md`, "Traps", says it for
  every lane.

- 2026-11-23 (the map-client lane, E24 M4 T6, `map-client/e24-m4-t6`; **a small fix of yours**):
  a hosted battle prints `sound: not found: BUTTON.WAV` (`h3-map-view window --record` of
  `sea-landing-guards-s1`'s record): `window.rs`'s `Library::load` passes the layout's `[options]
  sound = "button.wav"` (`layouts/battle.toml` line 982), which `audio::Library::load` upper-cases
  with its extension, while `Heroes3.snd`'s entry is `BUTTON` (`SndArchive::find` compares whole
  names; the shell's `BUTTON_ENTRY` and the test's `"BUTTON"` have it right). So the combat
  options dialog's buttons press silently, hosted and probably in `h3-view window` too (not run).
  The stem's the fix (`sounds::stem`'s way in `h3-map-view`).

- 2026-11-23 (the adventure lane, E08 T141a, `adventure/e08-t141a`, `cross-lane`; **in your
  paths, nothing else to do**): the wire's `GameObservation` gained `hero_list` (protocol v81: the
  viewer's list of heroes in the original's order, GAM-HER-003); `h3-view`'s
  `game_record/tests.rs` literal gives it empty. Four new `GameEvent`s (a Prison's), which
  your `match`es did not need.

- 2026-11-21 (the rmg lane, E14's refinement, RMG-Q1; **for later, nothing to do now**): a random
  map generator is now planned: E14 ports the original's to give the same map per seed
  (`docs/epics/E14-original-map-generator.md`). CLT-STUB-12 (Begin with a random map) lifts when
  E14 increment 6 hands the generator over; this inbox gets its call then.

- 2026-11-20 (the adventure lane, E08 T134a, `adventure/e08-t134a`, `cross-lane`; **informational,
  nothing to do**): the adventure replay format v22 (an Altar's `answer altar …` words); your
  save test reads the replay's own number since #1074, so it moves with it (this branch's own fix
  of the same line gave way to yours at the merge). For the shell's later screens:
  `DecisionView::Altar` (`AltarView`, `AltarOffers`) and `AltarOpened`.
- 2026-11-19 (the map client lane, E24 M4 T2d3, `map-client/e24-m4-t2d3`; **the common capture
  harness, informational, nothing to do**): `h3mem.Mem.message_box` now gives none while the spell
  book's dialog is on top (vtable 0x641DCC, `Mem.spell_book`), as it gives none under the level-up
  dialog; `Mem.boats` entries carry their record `index`; new `Mem.mana`, `Mem.modal_answer`. The
  rest is `h3map.py`'s (a map sequence's book and `[[cast]]` table; a sound run lets the clock run
  before its settling). The runbook's "A cast on the map".

- 2026-11-19 (the adventure lane, E08 T128, `adventure/e08-t128`, `cross-lane` with the user's
  consent; **one line in your file, nothing to do**): `h3-battle-client`'s
  `bin/h3-view/situation.rs` writer `Map` literal gains `banned_artifacts: Vec::new()`
  (`h3_map::writer::Map::banned_artifacts`, E08 decision 375: the map's bans beside the editor's
  default ones).

- 2026-11-18 (the map client lane, E24 M4 T2a2, `map-client/e24-m4-t2a2`, `cross-lane` with the
  user's consent; **one word in your test, nothing to do**): the common catalogue
  (`clients/text/keys.toml`) gains ADVEVENT.TXT's records (the map's finds' texts, `map.find.*`),
  so `h3-battle-client`'s `text::tests::the_committed_catalogue_parses` lists `"ADVEVENT"` among
  its tables now (and its comment says why). Also common and additive: `h3_ui::message` gains
  your `h3_view::message`'s pictures (`Picture`, `pictures`, `slot_ids`, `Rows`, `Slot`, copied
  with their tests) and `told`, a style-1 box of up to three pictures; `h3-view` is unchanged.

- 2026-11-17 (the map client lane, E24 M4 T1b1, `map-client/e24-m4-t1b1`; **the capture harness,
  rebuild `xdd.dll`**): `xdd.c` takes `<seq> seed <value>` (its
  8.: the main thread's C library seed at its next clock read; `Game.seed`,
  `h3drive.to_scenario(..., seed=)`), and its acknowledgement has a sixteenth field (the seeds
  set): `h3drive.ACK_FIELDS` is 16, so a run with an `xdd.dll` built before fails as stale where it
  reads the acknowledgement whole (a forced roll, a batch's or a sequence's checks, a seed):
  rebuild it with `clients/capture/setup.sh` (`h3shell.py`'s recipes
  run under `H3FROZEN` and need no seed). `h3mem`'s `status_items` also returns kind 5's items
  (2190 to 2193), `Mem.other_turn` is new; `h3map.py` alone gained the rest.

- 2026-11-17 (the town lane, E09 T37a, `town/e09-t37a`, `cross-lane`; **your test literal, and
  for the shell's town screens later**): protocol **v70** adds `GameObservation::tavern` (the
  viewer's two tavern heroes as the tavern's held hero screen shows them: `TavernHero`, its head
  `TavernHeroHead`, its lists) and the events `TavernOffered` and `TavernPartSeen`. `h3-view`'s
  `game_record/tests.rs` literal gained `tavern: [None, None]`.

- 2026-11-17 (the map client lane, E24 M4 T1a, `map-client/e24-m4-t1a`; **two additions to the
  common crates, nothing of yours changed**): (1) `h3_ui::message`, a copy of your
  `h3_view::message` trimmed to styles 1 and 2 without pictures (`layout`, `Open`; an origin
  comment; E24 design §5.1), for the adventure map's message boxes; `h3-view` is untouched: switch
  to it when you like (the map lane adds the pictures at its M4 T2), or tell this lane if you want
  it shaped otherwise. (2) The capture harness: `xdd.dll`'s table forces two more draws
  (`week_name` 0x4C87A6, `month_name` 0x4C8FCC; `h3drive.ROLLS` grew by two), so a run with an
  `xdd.dll` built before fails its count of redirected calls: rebuild it with
  `clients/capture/setup.sh`; `h3map.py` alone gained the rest (a sequence's `move_reminder`,
  `rolls`, Enter and Escape, the `date` and `player` lines, the live part's `[[turn]]`).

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
- 2026-11-14 (the server lane, E16 M5 T20, `claude/sweet-gauss-ngra43`; **a protocol version
  taken**): protocol **v65** (after the town lane's E09 T28a's v64): a whole game is void when the server's own
  commands in one of its battles reach `[limits] system_commands_per_battle` (10 000) with the
  battle still open (a battle both of whose sides the server's computer plays, which it did not
  end; SRV-Q35). Its connections hear `Goodbye { CommandLimit }` (until now a battle's alone), its
  journal goes to the void, it leaves the lobby; an in-process `GameSession` that is void
  (`GameSession::void`) rejects every command `GameReject::NotStarted {}`. No new message or
  field. Show the goodbye's reason for a whole game too if you show it; nothing else to build.
- 2026-11-14 (the town lane, E09 T28a, `town/e09-t28a`, `cross-lane` with the user's consent;
  **your path changed, informational**): protocol v64's `wire::game::Adventure` gains
  `garrison_heroes` (a player's own garrison heroes, `wire::game::GarrisonHero`), so
  `h3-view`'s `game_record/tests.rs` literal took `garrison_heroes: Vec::new()`. New wire
  variants a client may meet: `TownCommand::Heroes`, eight `TownReject`s, the adventure events
  `GarrisonEntered` and `GarrisonLeft`.

- 2026-11-14 (the server lane, E16 M5 T19, `claude/gracious-maxwell-gu6rjb`; **a protocol
  version taken**): protocol **v63** (after T18's v62), 2b's reviewer's findings:
  `GameReject::WaitingForLevelUp {}` no longer names whose level-up holds the game (SRV-Q31:
  show only that the game waits, as `GameClock`'s `waits`); the lobby's `wire::game::MapGameInfo`
  gains `clock` (`OfferClock`, the game's own: the offer's at its creation, which a restart keeps
  whatever the offer's is now; show it for a listed game rather than its offer's); a seat whose
  turn or battle side's chess clock ran out gets no battle commands in its `GameTurn` (the
  computer plays the side at once); the join that starts a game now tells every player its clock
  as it runs (before, the first turn's timer looked stopped until the next reading). Nothing else
  to build.
- 2026-11-14 (the server lane, E16 M5 T18, `claude/awesome-sagan-lue93w`, `cross-lane` with the
  user's consent; **a protocol
  version taken**): protocol **v62** (after the adventure lane's T115b's v61): the server bounds a whole game's seat's commands
  (`session::game::CommandBounds`, `GameOptions::commands`; `[limits] commands_per_turn`, 1 000,
  and `commands_per_battle`, 4 000). Past its turn's bound a seat's map commands (an adventure's,
  a management one, a town's) are rejected `GameReject::TurnLimit {}`, while ending the turn,
  answering a decision and battle commands stay accepted; past its battle's bound the server's
  computer plays its side for the rest of the battle (the system's `SystemCommand::Battle`
  events, as for a side whose chess clock ran out) and its own battle commands are rejected
  `GameReject::BattleLimit {}`. `GameTurn` leaves out what a bound refuses (no `GameTurn` when
  nothing is left). Show the two rejections if you show rejections; nothing else to build.
  **Your path changed:** `h3-battle-client`'s `src/game_seat/tests.rs` builds its `GameOptions`
  with `commands: CommandBounds::NONE` (the in-process host vouches for its commands).

- 2026-11-14 (the adventure lane, E08 T115b, `adventure/e08-t115b`, #914, `cross-lane`; **your path
  changed, for your review**): protocol v61 adds the adventure observation's `kinds` (the kind
  marks of the viewer's team), so `h3-view`'s `game_record/tests.rs` snapshot literal gained
  `kinds: Vec::new()`; also new: `Known::Visited` and the adventure events `NothingGained`,
  `SirensLoss`, `CreaturesUpgraded`, `KindKnown` (your readers' wildcards skip them).
- 2026-11-14 (the server lane, E16 M5 T17, `claude/admiring-lovelace-jlv0hu`; **a protocol
  version taken**): protocol **v60** (after the town lane's T27's v59): a map offer shows how its games are timed,
  `wire::game::MapOffer`'s `clock` (`wire::game::OfferClock`: `turn_ms`, none for unlimited, an
  offer's one of the original's 1, 2, 4, 6, 8, 10, 15, 20, 25 or 30 minutes; `level_up_ms`, none
  when the game waits for a level-up; `battle_ms` and `increment_ms`, each side's chess clock in a
  battle between two players' heroes under a limited turn). The server's whole games are timed
  by their offer now (`[[map]] turn_minutes`, 60 s a level-up by default), so `GameClock` is told
  with running timers; T16's note above stands. Nothing to build unless your lobby shows the
  offer's clock (it decodes the new field with the crate).

- 2026-11-13 (the server lane, E16 M5 T16, `claude/charming-edison-866oew`; **a protocol version
  taken**): protocol **v58** (after the adventure lane's T115a's v57), the whole game's clock: `ServerMessage::GameClock { n, clock }`
  (`wire::game::GameClock`: the player's own `turn` timer, its battle's chess clocks `battle`
  against another player's hero (`Duel`'s attacker and defender), its own `level_up` time, and
  `waits`, the game waiting for another player's level-up), each `Timer` the milliseconds left
  when sent and whether it runs (count it down locally; a battle side at 0 is the server's
  computer's for the rest of the battle). Numbered and recorded: after a command's other
  messages and before the `GameTurn`s, alone when a timer ran out, and after a `GameSnapshot`
  that leaves something to tell. In an untimed game (every game until the server lane's T17)
  only `waits` is ever told. At a timer's end the server acts for the player with the system
  actor's commands (T14's `GameCommand::System`), told as every command's. Your readers'
  wildcards skip it; showing it is yours (E28's screens). **Your path changed** (`cross-lane`,
  the user's consent): `GameOptions` gained `clock`, so `h3-battle-client`'s
  `game_seat/tests.rs` builds its options with `clock: Clock::UNLIMITED` (one line and its
  import).

- 2026-11-13 (the adventure lane, E08 T115a, `adventure/e08-t115a`; **CLT-Q40's amounts, and the
  wire**): a hero's battle bonuses reach the battle by source: the morale and luck no once-mark
  names (a Pandora's Box's, an event's) as `EffectSource::Temporary`, each once-mark's own
  amounts as `EffectSource::Visit { mark }` (the Warrior's Tomb's mark 0: −3 morale; a looted
  Pyramid's 1: −2 luck; increment 12's from 2 with T115b), the original's +0x105 lines. On the
  wire (protocol v57) the bonuses left `HeroDetails` for `OwnMapHero::bonuses` (with each mark's
  amounts) and `::timed` (the Magic Well's and the Stables' marks), changed by the adventure
  events `BonusChanged`, `OnceMarkChanged` and `TimedMarkChanged`. No client literal moved.

- 2026-11-13 (the adventure lane, E08 T114b, `adventure/e08-t114b`, `cross-lane` with the user's
  consent; **your test changed, nothing to build**): protocol **v54**: the wire's
  `GameObservation` and `GameReveal` gain `garrisons` (`wire::game::MapGarrison`, the map
  garrisons a player sees), so `h3-view`'s `game_record/tests.rs` literal gained `garrisons:
  Vec::new()`; the events `GarrisonChanged` and `GarrisonStackSeen` are new (a record reader that
  matches every event kind needs their arms).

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
- 2026-11-12 (the server lane, E16 M5 T7a1, branch `claude/keen-tesla-q5uxid`;
  informational for `h3_view::game_record`): protocol **v44**: a game's player may get a fresh
  `GameSnapshot` after a command's messages (before its `GameTurn`, never while a battle is open
  in its view), which replaces its view; a bounded record begins with its newest kept snapshot.
  `GameReveal`'s tiles are packed (a palette and per level a rectangle); your reader's wildcard
  still skips it.

- 2026-11-12 (the server lane, E16 M5 T5c, branch `claude/optimistic-meitner-j73r89`; **your
  rule followed, your docs to update**): a game's battle's last `Snapshot` is sent as your note
  of 2026-11-12 asked (protocol v43): the player's very next message after the `GameEvents`
  holding `BattleEnded`, none when those events open another battle for it; `SRV-STUB-14` is
  lifted, so `h3_view::game_record`'s doc ("the game sends no last snapshot yet") is stale. A new
  message `GameReveal` (what the player newly sees on the map) comes after it when the player's
  explored tiles grew; your reader's wildcard skips it.

- 2026-11-12 (the adventure lane, E08 T110, branch `adventure/e08-t110`; the capture harness, informational): `h3adv` gains a garrison's exchange as a screen (`garrison`, vtable 0x643890; `garrison_dialogs`, `bar:selected`, `bar:clicks`, `creature_windows`), the battle plan `{ book = "<spell>", then }` (the key C at each side's first stack's turn; `book:<side>`; `h3mem`'s stacks gain `spells`, `battlefield` gains `anti_magic`), a step's `cast` (the adventure book), a list of `hint` tiles (`hints`; an unexplored tile's hint says so), an end-turn step's `to_day`, `skip_quietly`, the hero screen's `morale` and `luck` (items 116, 117) with `popup:lines`, and `garrison:x,y`, `anti_magic`, `fountain:x,y`, `spring:x,y`, `hero:bit:<n>`, `hero:word:<offset>`, `dialog:items|boxes` (`h3mem.garrisons`, `battle_hero`). **Behaviour changed:** `h3drive.gold_bonus` clicks each row's arrow until the memory reads Gold (at most four: a heroless town player has no Artifact); `hint_at` parks the mouse first and reads until two reads agree (at most 3 s); `play_turns` gives no order once the battle is decided; an action's `row:` and `+` fields; a recipe's `+anything odd` kept beside the notes. The harness check passed. `clients/capture/README.md`, "Garrisons and the bonus visitables".

**E17's leftovers** (placed at its closure, M7 T4, with the user): each waits for the work named;
the battle client's code is this lane's, so the lane builds it then.

- **With E24 M4 T5** (the map client's battles; its inbox told, 2026-11-12): M6 T5e, the captured
  artifacts' message after Eagle Eye's (deferred by the user, 2026-11-07;
  `captured_artifacts_message` 0x4772B0, design §12.21: GENRLTXT 31, eight artifact pictures a
  box through `h3_view::message::pictures`, a pickup sound each), its list the adventure's
  capture (HER-ART-004) told to the winner's owner, a server's seat with it; CLT-Q4, the
  background variants 0 and 1 (read from the wire since M7 T3b1; recorded once a battle has trees,
  mountains or dead vegetation around it; NOTES, "Battlefields and boats"); `CLT-STUB-4` (a live
  game's battle takes no Auto Combat switch: the computer's choices for the human's side need the
  host's state).
- **With E24 M5** (hot seat): `CLT-STUB-5`, a hot-seat battle between two of the host's humans
  (design §13.4).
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
