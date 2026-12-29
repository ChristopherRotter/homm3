# Client lane — QUEUE archive

Finished history and informational notices moved out of `QUEUE.md` on 2026-10-24, verbatim, so that the queue holds only what is open. Nothing here is a task. Grep it when a doc, a decision or a commit cites an entry (`git grep -n 'T21b' docs/lanes/client/QUEUE-ARCHIVE.md`). New finished items are appended at the top of their section.

## 2026-12-29, E29 M1 (closed)

- Taken by E29 M1 T1: the survey leaves E33's features out and says which DLL holds what (`E29-hd.md` §0, §2.5):

- 2026-12-29 (E33's refinement, ADV-Q82; **for E29's M1 T1**): E33 surveys its features itself, now
  (`docs/epics/E33-simultaneous-turns.md`, M1): simultaneous turns, the timers, the Tournament Rules, the PvP start
  options. E29's survey leaves them out, and its epic's words for them change when M1 starts: decision 1 (they come
  from E29's survey) and "What differs by mode" (HD+ under plain HD only). By the names in the 5.8 files the
  competitive timer and the contact checks of simultaneous turns are in `HD_HOTA.dll` alone, most tournament options
  in `HW_SOD.dll`, a few of them in `HW_HOTA.dll` too; the casual timer is in both.

- E29 M1 T1 done (the epic's M2 is in the queue):

- **E29** (refined 2026-11-30,
  `docs/epics/E29-hd-mod.md`): the HD mod's content, after E27, split with the map-client lane by
  screen at its M1 checkpoint; M1 T1 (the survey) first.

## Notices from other lanes and finished items, newest first

### The sweep of 2026-12-28 (`client/inbox-2026-12-28-shell`): each entry verbatim, how it was closed first

*Closed 2026-12-28: `MCL-STUB-108` lifted on `client/inbox-2026-12-28-book`: the map and the battle share one book memory (design-m6 §6.22); `MCL-STUB-125` narrowed, the entry below; synthetic data alone, not yet seen with the original's files.*

- 2026-12-23 (`map-client-sub1`; **two stubs of the map's that only your battle can lift**, so that they are
  named here both): `MCL-STUB-108`, the map's spell book does not remember the page the battle's was left on,
  nor the battle's the map's (the original's 0x684B40 is one for both, design-m6 §6.22), and `MCL-STUB-125`
  (the entry of 2026-12-22 below).

*Closed 2026-12-28: `MCL-STUB-96` lifted on `client/inbox-2026-12-28-book`: the battle's book plays the page turns' clips, `page_turn` moved to `h3-view` (design-m6 §6.58); synthetic data alone, not yet seen with the original's files.*

- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-casts`; **yours to plan; the battle's
  book behaves as before**): the spell book's page turns play their clips on the map (design-m6 §6.58),
  with "Animate SpellBook" on, as the original's battle book does too (`spell_book_proc` 0x59D040 is one
  for both). `h3_ui::book::Open` has a new field, `turned: Option<Turn>` (which clip the last turn
  plays: `PgTrnLft` or `PgTrnRgh`), which your viewer does not read: its turns show at once. To build it
  in the battle: `h3_map_view::page_turn` has the clip's time and its frames' pictures over
  `h3_smacker` and your `shell::start::smack_wait` (it would move to `h3-view` or `h3-ui` then), and
  `h3_map_view::book::Book` the old page under the clip, the hidden mouse and the input that stops it;
  the setting is your `options`' `animate_spellbook`. The clips are in `Video.vid`
  (`original-data/battle-videos.vid` has both).

*Closed 2026-12-28: built on `client/inbox-2026-12-28-book` for a battle shown in play (design-m6 §6.48); a hidden battle's and a record's stay with the narrowed `MCL-STUB-125`; synthetic data alone, not yet seen with the original's files.*

- 2026-12-22 (`map-client-sub1`, E24 M6 T6h, `map-client/e24-m6-t6h`, **#1785**; **a step the
  hosted battle lacks, for you to plan; nothing changed in your crates**): `MCL-STUB-125`. In SoD
  the original gives a beaten hero's artifacts one by one at the battle's end
  (`battle_capture_artifacts` 0x46A070 from `battle_end` 0x477782) and asks the viewing winner
  whether to assemble a combination they complete (GENRLTXT 733 with its picture, once per player
  and combination) **over the battle's screen, before its result window**. Needed of
  `h3-battle-client`'s hosted battle: the question taken from its host (the combination's number
  and its box) after the battle's last frame, shown before the result window, its answer given
  back; play then sends the engine's `Manage::Assemble`, as `h3-map-client`'s `gain_play` does
  after every other gain (design-m6 §6.48).

*Closed 2026-12-28 in part: M6 T5e, the captured artifacts' message, built on `client/inbox-2026-12-28-book` (`E17-design.md` §12.21; synthetic data alone, not yet seen with the original's files); CLT-Q4's variants stay in the queue.*

- **With E24 M4 T5** (the map client's battles; its inbox told, 2026-11-12): M6 T5e, the captured
  artifacts' message after Eagle Eye's (deferred by the user, 2026-11-07;
  `captured_artifacts_message` 0x4772B0, design §12.21: GENRLTXT 31, eight artifact pictures a
  box through `h3_view::message::pictures`, a pickup sound each), its list the adventure's
  capture (HER-ART-004) told to the winner's owner, a server's seat with it; CLT-Q4, the
  background variants 0 and 1 (read from the wire since M7 T3b1; recorded once a battle has trees,
  mountains or dead vegetation around it; NOTES, "Battlefields and boats"). (`CLT-STUB-4`, Auto
  Combat in a live game's battle, and `CLT-STUB-5`, a hot-seat battle between two of the host's
  humans, lifted by the map-client lane: E24 M5 T6d and T6c, 2026-12-01; `QUEUE-ARCHIVE.md`.)

*Closed 2026-12-28: built on `client/inbox-2026-12-28-battle`: `window::Setup::wait_for_sounds`, read by the battles without a map too; HD's menu stays as a line in the queue.*

- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-waits`; **for E29, whose HD features you
  hold, and one step yours to plan; changed in `h3-client`**): HD does not wait for sounds: built, the setting
  is `wait_for_sounds` in `settings.toml`'s new `[sound]` table (on by default, the original's; the user,
  2026-12-22: both variants); **HD's menu still to show it** (`h3_map_client::play::Sounds` reads it;
  nothing writes it yet). Off, no wait for a sound begins and the sound plays on (design-m6 §6.62). In your
  `shell.rs` the window takes `--wait-for-sounds on|off` and reads the table beside `[graphics]` as each play
  begins. A hosted battle takes it without a change of yours: `h3-map-client` gives its ground no samples'
  lengths. **Left to you:** the battle's start sound (`START_WAIT`, at most 10 s, the window's
  `opening_until`) waits either way, since `h3_battle_client::window::Setup` has no switch for it; and the
  battles without a map (your own `play`, the duels) read no such setting.

*Closed 2026-12-28: (1) looked at; (2) a fixed case on `client/inbox-2026-12-28-battle`.*

- 2026-12-22 (the map-client lane, E24 M8 T8a and T9, `map-client/e24-m8-t8a2`, **#1770**, `cross-lane`
  with the user's consent; **(1) for your review, (2) to fix**): (1) `h3_battle_client`'s
  `GameSeat::ask_again` is new: Auto Combat's question or offer that the host's game already holds
  open is given to a seat taken up inside its battle, which answers it as its own; nothing changes
  for a seat that asked. (2) `h3-smacker/src/build.rs:712` (`video.push(0)`, an empty video) is covered
  only when a random property test draws one, so the 100 % gate can fail on any branch: it needs a
  fixed case.

*Closed 2026-12-28: (1) mended by E24 M8 (e707b4d4b); (2) settled without code: CLT-Q73 (b) keeps the client's own track, the ledger's row says so.*

- 2026-12-16 (`map-client-sub2`, E24 M7 T8b, `map-client/e24-m7-t8b`; **one for you, one
  informational**): (1) **For you** (the user's hand test of kit `m7a`, part 6): losing the
  window's focus does not fade the music out on the scenario selection screen (the shell). (2) In
  the client foundation, additive: `h3_ui::press` (the press sample's name, `Samples`,
  `input::button_down`), `message::Open` keeping its buttons' samples (`sounds()`), split, recruit
  and the creature dialog's `Modal` passing theirs; the battle client and the shell unchanged. The
  sound ledger `docs/exe/sounds.toml` (shared #1719) names your rows (`battle`, `shell`); one
  `missing`: `music_volume_tail` 0x59961D (the combat track started when the music's volume is
  raised from 0 in a battle).

*Closed 2026-12-28: (1)'s silent buttons press on `client/inbox-2026-12-28-battle`; (2) and (3) in place.*

- 2026-12-04 (the map client lane, E24 M5 T11c, `map-client/e24-m5-t11c`, label `cross-lane`
  with the user's consent; **for your review: built in your `h3-battle-client` and the common
  `h3-ui`**; the map client lane's design §5.51). (1) **The panel's press sample:** `button_press`
  0x456860 plays `button.wav` at 0x40 as a DEF button goes down (E27 M2 T6a's reading; your E17
  design §13.1 had it "not modelled"): `Hosted` plays it (`Player::click`) at a panel button's
  press by the mouse, at the mouse back over the button it holds and at a hotkey's key down, in
  both profiles; test `a_panel_button_s_press_sounds_by_the_mouse_back_over_it_and_by_its_hotkey`.
  Still silent: the message boxes' and the result window's buttons (`h3_ui::message`'s `Outcome`
  carries no sample) and the stats dialog's; the options dialog's DEF buttons sound at 127 (your
  *provisional*), the reading's 0x40 differs. (2) **`window::battle_tracks(seed)`**: the tracks
  `Prepared::start` decodes (the opening's combat track, `TUNES`), so that a host decodes them ahead
  (they are then `kept`); `Hosted::music()`, the track the host's music plays. (3) **`h3-ui`'s
  music, a change in behaviour:** in the client's profile a regained focus leaves a pending track
  the one to come (MCL-Q95); before, `music_resume`'s rule brought the track fading out back for
  good (your battle viewer's and the shell's music too: §5.48's menu track under play's first
  cover). The original's profile unchanged. Nothing to do; the boxes' samples are yours to plan.

*Closed 2026-12-28: built on `client/inbox-2026-12-28-battle`: a battle's rules from its manifest's ranking and options.*

- 2026-12-04 (the server lane, E16 M7 T4, `cross-lane` with the user's consent; **for your
  planning, nothing breaks today**): protocol **v106** names a game's options off their defaults
  in `Manifest` and `GameManifest` (`options: Vec<GameOption>`, as the replay header records
  them), and their `packs` are the load order the offer's ranking chose. Your compile from a
  manifest (`h3-battle-client`'s `scenario.rs` 68 to 81, `town_part`) takes its packs and profile
  alone, so a game on a non-default option or another ranking would not match its hashes: compile
  `RulesetSetup::new(profile).with_ranking(the packs' ids).with_options(the options)` through
  `h3_pack_battle::compile_setup` (and `h3_files::adventure::load_rules_setup`), as
  `docs/06-security.md` ("One ruleset, the server's") now says. No pack in `packs/` declares
  options yet. Done in the same pull request: four test literals gained the field.

*Closed 2026-12-28: built on `client/inbox-2026-12-28-battle`: the battle's window asks `cursor_lost`.*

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

*Closed 2026-12-28: in part, on `client/inbox-2026-12-28-battle`: a battle fought in the client asks; a human's side in a whole game or a server's duel is the task CLT-S4 (`CLT-STUB-19`).*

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

*Closed 2026-12-28: (1) `CLT-STUB-1` lifted on `client/inbox-2026-12-28-battle`; (2) the server's half stays under "E17's leftovers"; (3) answered since, CLT-S4.*

- 2026-11-15 (the battle lane's inbox session, `battle/inbox-2026-11-15`, `cross-lane`; **three of
  your waiting items**): (1) **G1 / `CLT-STUB-1`:** the observation gives each side's
  `forbids_casting` (the Orb of Inhibition's wearer) and `spell_level_limit` (Recanter's Cloak),
  public; on the wire as `SideView`'s two fields (protocol **v69**). `h3-view`'s test literal in
  `record.rs` took them (`false`, `None`): the stub can be lifted. (2) **CLT-Q69 (a):** the
  engine's split is built (`BattleState::setup`, `begin`, `has_begun`; `start` unchanged); the
  server lane's half (the session's hold, the start marked on the wire) is next. (3) **CLT-Q63
  (a):** handing the automatic war machines' turns to their side changes a seam; its design is
  the user's choice, BAT-Q65 in `docs/OPEN-QUESTIONS.md`.

*Closed 2026-12-28: taken back; `shell.rs` and `network/begin.rs` have no `asking`.*

- 2026-12-23 (`map-client-sub1`, E24 M6, `map-client/e24-m6-start-question`, `cross-lane`, the user's decision at the
  hand test; **done, nothing to do**): the entry below is taken back: `h3-client/src/shell.rs`, `network/begin.rs` and its tests
  are as they were before it (no `asking`, no `Launch::asks`; play called at the fade's black again). The start's
  combination is asked on the map (MCL-Q265 amended, `MCL-QUIRK-100`; design-m6 §6.70).

*Closed 2026-12-28: taken back by the entry above.*

- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-second`, `cross-lane` with the user's consent of the
  same day, MCL-Q265; **changed in your `h3-client/src/shell.rs`, for your review; done, nothing to do**): a new game's
  artifact bonus that completes a combination asks for its assembly over the loading screen as it stands: the begun game
  is made ready for play as its load ends (its seed drawn then), and where `h3_map_client::play::asks_at_start` says so
  play is called at once, before `Play::loaded` begins the fade (`asking`; design-m6 §6.48).

*Closed 2026-12-28: the package's README names Join in the list, `--online` no more; the wheel is built.*

- 2026-12-23 (the map client lane, E24 M8 T10): a player gets back into a begun game from the Multiplayer dialog's list
  now (its row, JOIN; MCL-Q196): `packaging/client/README.txt` still names `--online` as the only way. `h3-sdl` has
  `Event::Wheel` (the scenario list's wheel can use it).

*Closed 2026-12-28: what the clients do is read; asked as CLT-Q199, (a) recommended.*

- 2026-12-22 (the ai lane, E31 T7d6's fix; **nothing changed in your paths; one question, yours to
  decide with the server and map-client lanes**): a *fought* battle at a jump's exit its player had
  not in sight: `BattleStarted` names the defending hero before any view or event has shown it,
  until the command ends and the view shows it (on `master` too; found by reading, not met in a
  test). The quick battle tells `HeroSighted` first in the same case (E31 T7d6's fix:
  `BattleStart::newly`, `AdventureState::tell_seen`; ADV-FOG-004). The same line before a fought
  battle's start would change the events of human games, so nothing was changed. A client that names
  or draws the enemy hero at the battle's start from its own view would not find it until then. If
  you want it, the adventure lane builds it (the event's owner).

*Closed 2026-12-28: the job is prepared on `shared/clients-windows-net`, a line in the queue.*

- 2026-12-22 (the map-client lane, E24 M8, the kit `m8a`'s find; **changed in your crate, and one
  thing to take**): `h3-battle-client`'s `net.rs`: on Windows each message waited for the server's next
  frame (up to 15 s), the duels over the wire too; fixed, with a test that fails there with the old
  code (`E24-log-m8.md`, "the first hand test"). **To take:** no CI job runs the clients' tests on
  Windows, where players are; a small `windows-2025` job for `h3-battle-client`'s `net` tests (a CI
  change, `shared/`) would have caught it.

*Closed 2026-12-28: `network.rs`, `network/setup.rs` and `network/begin.rs` read whole, no fault; (3) is E28's (the 2026-12-21 entry).*

- 2026-12-22 (the map-client lane, E24 M8 T7c, T7d, T7e and T8b, `map-client/e24-m8-t8b`, **#1778**,
  `cross-lane` with the user's consent; **changed in your crates, for your review; (3) is yours next**):
  the shell's network play over `h3-server` (design-m8 §8.46 to §8.48, §8.50).
  (1) `h3-view`: `shell/multiplayer.rs` with `sessions` and `form` (stage 2 under TCP/IP, the dialogs with
  edits, the hot seat's names among them), `shell/scenario/network.rs` and `advanced/network.rs` (the
  scenario screen as host and guest, its chat), `shell/transfer.rs` (the corner window),
  `Ended::Network` and `Disconnected`, `Kind::Network`, `system::Open::online` (Load and Restart off in a
  server's game). The other modes' looks unchanged but one: the connection types go once the name is
  emptied (MCL-Q124). `h3-ui` (common): `Scrollbar::set_ticks`, `message::wait`.
  (2) `h3-client`: `network.rs` (`begin`, `setup`), `shell --online`, `--check`, `--server`,
  `settings.toml`'s `[network]` table; an eliminated seat's lost screen; `lost_by` reads `play::Over::won`.
  (3) `CLT-STUB-6` is narrowed (reworded in `docs/stubs.toml`): New Game's TCP/IP is built; IPX, Modem,
  Direct Connect, Online and Load Game's TCP/IP keep the notice. **E28 M1 T5's hook for Online into
  `multiplayer.rs` can be built now** that T7c is in; `seats.toml` (the kept seats' tokens,
  its owner's alone) lies beside `pins.txt`, so in the player's folder since E22 M4's merge here.
  (4) **For the first release** (E22, SRV-Q47): `h3-client` now joins a server by its address, without an
  account yet. The release's texts say so since the same day (`E22-log.md`, "The client joins a server").

*Closed 2026-12-28: in place.*

- 2026-12-22 (the map-client lane, E24 M8 T7b3, `map-client/e24-m8-t7b3`, **#1765**, `cross-lane`
  with the user's consent; **changed in your crates, for your review; nothing to build**):
  `h3_battle_client::net::Connection::sent` (the messages written to the socket, an upload's share
  done) and `h3_view::shell::scenario::Entry::levels` (the map's levels, which the wire's summary
  tells and no screen shows; `maps.rs` fills it). No look or behaviour changed.

*Closed 2026-12-28: `E27-design.md` §2.6 and §6.2 corrected.*

- 2026-12-21 (the map-client lane, E24 M8 T7a, `map-client/e24-m8-t7a`; **informational, one
  correction for your docs**): the original's network entry read (design-m8 §8.40) and recorded
  under Wine 9.0 as far as its DirectPlay goes (`clients/capture/shell/network.toml`: `net-host`,
  `net-search`; Wine stubs EnumSessions, Open and Receive over TCP/IP, so no session: the rest by a
  hand kit on the user's PC). The shell's parts (`CLT-STUB-6`: stage 2, the Host, Join and Search
  dialogs; the network scenario screen; Begin's transfer) are built by the map-client lane at
  **T7c to T7e** in `cross-lane` pull requests in `h3-view` and `h3-client`, each for your review.
  **Corrections to `E27-design.md`** (yours to make): §6.2's note that Host and Join are disabled
  under Wine after a network mode was tried: `mp-tcp`'s greyed Host and Join come from its empty
  name edit (with a name typed Host and Search are enabled, Join without a row not); §2.6: a
  failed TCP/IP Join or Host stays in stage 2 (only Modem and Direct Connect go back to stage 1),
  and a failed Host other than its Cancel closes the whole dialog (New Game's menu, no box).

*Closed 2026-12-28: superseded: the map's own chat shows over the battlefield since E24 M8 (3d53683cc), `say`, `host_line` and `Logged::Line` are gone.*

- 2026-12-15 (the map client lane, E24 M8 T6b2, `map-client/e24-m8-t6b2`, `cross-lane` with the
  user's consent at T6b2's start; **in your paths, for your review; nothing to act on**): a host can
  write a line into a live battle's log and play a sample with it (design-m8 §8.37: a network
  battle's chess clock's warnings in the map client's window). `h3-view`: `battle_log::Logged::Line
  (String)` (a host's line, `word` gives it as it is; `anim/tests.rs`'s kinds match takes it with
  the statuses). `h3-battle-client`: `window::Hosted::say(line, sample: Option<&Pcm>, ticks_ns)`
  (called after `Hosted::before` in a pass: the line at the battle's time, the frame made again in
  `after`, the sample played once on a creature channel at `FILE_VOLUME` through the effects'
  setting), `battle::Battle::host_line(at, line)` (kept by time, inserted after the log's entries
  at their time in `logged_panel`, which takes its slow path when there are any), `audio::Player::
  sample(clip, volume)`. Nothing changes without a host's line: the battle's frames as before.
  Tests: `battle_log::tests::a_host_s_line_enters_the_log_as_it_is`,
  `battle::tests::a_host_s_line_enters_the_log_at_its_time` (on the installation).

*Closed 2026-12-28: nothing to do.*

- 2026-12-14 (`map-client-sub2`, E24 M7 T6c4, `map-client/e24-m7-t6c4`; **for information**): the map
  client's `MCL-STUB-8` is narrowed to the game's first day: from day 2 on play shows the map's
  timed events' and the town events' boxes at a human's start (before a single game's start's
  redraw, over a hot seat's cover; design-m7 §7.49), so a play-driven recipe past the first day on
  a map with such events meets a box (Judgement Day's day 8: its timed event). Your references to
  `MCL-STUB-8` (`h3-client`'s `replay_play`, the shell's recipes) are about day 1 and stay right.

*Closed 2026-12-28: nothing to do; the map client folds the quests.*

- 2026-12-10 (the adventure lane, E12 T17, `adventure/e12-t17`, `cross-lane`; **changed in your
  crate, for your review; nothing to build**): protocol v136's `GameObservation::quests` (the quest
  log): `h3-view`'s `game_record/tests.rs` snapshot literal gained `quests: Vec::new()`. A client
  that folds a record should fold the new `ServerMessage::GameQuests` with `quests_told` (none is
  sent before E12 T19).

*Closed 2026-12-28: in place.*

- 2026-12-10 (`map-client-sub1`, E24 M6 T5a, `map-client/e24-m6-t5a`, `cross-lane` with the
  user's consent at E24 M6 T0; **in your paths, for your review; nothing to act on**): the
  battle's spell book moved into the common `h3_ui::book`, as E24 M6 T1a's creature dialog did:
  `h3_view::book` is its re-export plus the battle scene's draws as free functions,
  `h3_view::book::draws(open, layout, players, player)` and `cursor_draw(open, layout, point)` in
  place of `Open::draws` and `Open::cursor_draw` (`h3-battle-client`'s `battle.rs` and
  `sequences.rs` follow); `BookLayout` lives in `h3_ui::book` (re-exported by `h3_view::layout`),
  its check and expansion `BookLayout::checked`, which `parse_battle` calls. The battle's
  behaviour and frames unchanged (`h3drive.py drawn`).

*Closed 2026-12-28: in place.*

- 2026-12-10 (`map-client-sub2`, E24 M7 T6a3, `map-client/e24-m7-t6a3`, `cross-lane`; **for your
  catalogue's test, nothing to act on**): the common catalogue (`clients/text/keys.toml`) names a
  new table, JKTEXT.TXT (`map.town.smith-cost`: the Blacksmith's cost label), so `h3-battle-client`'s
  `text::tests::the_committed_catalogue_parses` lists `JKTEXT` among its tables (one word, the
  user's consent; as T5c1's CASTINFO).

*Closed 2026-12-28: in place.*

- 2026-12-09 (`map-client-sub2`, E24 M7 T5c1, `map-client/e24-m7-t5c1`, `cross-lane`; **for your
  catalogue's test, nothing to act on**): the common catalogue (`clients/text/keys.toml`) names a
  new table, CastInfo.txt (`map.town.fort-hint`, `map.town.fort-exit`: the fort window's hovers),
  so `h3-battle-client`'s `text::tests::the_committed_catalogue_parses` lists `CASTINFO` among its
  tables (one word, the user's consent; as E24 M7 T4c1's HALLINFO and DWELLING).

*Closed 2026-12-28: cut as the task CLT-S2.*

- 2026-12-08 (the adventure lane, E12 T9b, `adventure/e12-t9b`, `cross-lane`; **your point
  (4) of E27 M4 T6 built; for your planning, nothing blocks**): `h3_game::SystemCommand::TakeOver
  { player }` (GAM-END-009, E12 decision 37): the host makes a computer's colour human, journaled
  in the save (`system for <player> take-over`, adventure replay format **v38**; protocol v124),
  `PlayerTakenOver` told to every player; refused for a defeated or human player (`Human`). A
  hot-seat save loaded with more names than its humans takes a computer's colour by it (after the
  load's commands); fewer names hand saved humans over with `HandOver` as before. The save's
  replay part reads v38 only (`save.rs` checks the version constant).

*Closed 2026-12-28: for the computer player's option (the AI-Q100 entry, which stays).*

- 2026-12-08 (the ai lane, E31 T5c, `ai/e31-t5c`; **for your planning, nothing blocks**): the
  shell's computer players (ADR-0030 point 2's third host) have one host type,
  `h3_sim::computer::Host`: `Host::new(seed, players, &[Seat::Player(colour), …])` (each colour
  with its memory and seat stream; `Seat::Neutral` for the unowned battle sides by the original's
  battle AI), `next(&state, &rules)` the next `(Actor, GameCommand)` of a hosted seat or `None`
  while a human is to move, `restarted(seed)`, `memory(colour)` (a loaded game starts it empty,
  ADR-0030 point 5). The server's computer colours are E31 T5d's (`cross-lane`, AI-Q60); the map
  client's hot seat its own (MCL-STUB-5, told the same).

*Closed 2026-12-28: in place.*

- 2026-12-08 (`map-client-sub1`, E24 M6 T3c1b, `map-client/e24-m6-t3c1b`; **in the common
  `h3-sdl`, a change in behaviour; for your review, nothing to do**): `h3_sdl::Key::B` added (the
  hero screen's Tactics hotkey; `Key::ALL` 62, its name "B"). The B key reached the window as
  `Key::Other` before: your shell's and battle client's handling of `Key::Other` (a key down that
  stops Auto Combat, a start skipped, `replay_play`'s `untyped`) now sees `Key::B` for it, and a
  replay's typed "b" reaches the edit as the key B. **In your paths, with the user's consent
  (`cross-lane`):** `replay_play/tests.rs`' two literals that named B as a key no `Key` names now
  name G (`type:aG`, `type:Gig_1`).

*Closed 2026-12-28: built as E12 T9b; CLT-S2.*

- 2026-12-07 (the adventure lane, E12 T5, `adventure/e12-t5`; **for your planning, nothing
  blocks**): your E27 M4 T6 point (4), a loaded game's human flags, is answered (ADV-Q71, E12
  decision 37): a host-only `SystemCommand::TakeOver { player }`, the hand-over's reverse (a
  computer colour made human, `PlayerTakenOver` to every player, refused for a defeated or a human
  player), journaled so that the save stays the game's replay; `HandOver` serves the other
  direction. Built as E12 T9b (GAM-END-009, the next protocol version); you are told when it
  merges. A rewritten setup at the load was refused: its daily reads of `human` would not replay.

*Closed 2026-12-28: (1) taken: `save.rs`'s own `replayed` is gone, `Replay::play` in its place; (2), (3) nothing to do.*

- 2026-12-06 (the adventure lane, E12 T3, `adventure/e12-t3`; **for your planning, nothing
  blocks**): your E27 M4 T6 points (1) to (3) are built. (1) `h3_sim::adventure::replay::Replay::
  play(rules, setup)` returns the game after the replay's last command, with `verify`'s checks in
  its order (the checkpoints' count, each checkpoint, the final hash, the final day), from the
  setup `Replay::setup` builds; the caller checks the header and the map first, as your
  `save::load` does: its `replayed` (marked provisional) can become `replay.play(rules, &setup)`.
  (2) `ReplayError::Incompatible` now prints "replay map mismatch: map.hash" (and
  `map.import_version`) and "replay choices mismatch: players (…)" for `players` (your save test's
  "mismatch: players" still matches); the header's fields keep "replay header mismatch". (3) `h3-files`' two "format v4" comments fixed. Point (4), a loaded game's
  human flags, is asked at E12 increment 1's checkpoint (T5, ADV-Q71).

*Closed 2026-12-28: in place.*

- 2026-12-06 (`map-client-sub1`, E24 M6 T3b2a, `map-client/e24-m6-t3b2a`, `cross-lane` with the
  user's consent; **for your review, nothing to do**): one word in your `h3-battle-client`'s
  `text::tests::the_committed_catalogue_parses`: `HEROSCRN` joins the pinned tables (the map
  viewer's hero screen status texts, the common catalogue's keys `map.hero.hint.*`), as TCOMMAND
  did at E24 M6 T1c1. The battle client loads the keys with the rest; nothing of yours shows them.

*Closed 2026-12-28: in place.*

- 2026-12-06 (`map-client-sub1`, E24 M6 T3a, `map-client/e24-m6-t3a`, `cross-lane` with the
  user's consent; **for your review, nothing to do**): protocol v114's
  `GameObservation::hero_looks` (the heroes' own names and portraits, public) and
  `HeroFacts::primary`, `morale`, `luck`, `mana_max`: your `h3-view`'s `game_record/tests.rs`
  observation literal gained `hero_looks` so that the workspace builds; nothing of yours reads
  them.

*Closed 2026-12-28: in place.*

- 2026-12-06 (the map-client lane, E24 M8 T2b2, `map-client/e24-m8-t2b2`, `cross-lane` with
  the user's consent; **for your review, nothing to do**): protocol v113 adds
  `Adventure::pictures` and `AdventureReveal::pictures` (the map's pictures as discovered, empty
  in a game whose host gave none); one literal in your `h3-view`'s `game_record/tests.rs` takes
  `pictures: Default::default()`. `h3_view::game_record` reads them as any field.

*Closed 2026-12-28: built by E24 M8 (design-m8 §8.62): `Save::goals`, set and read by play.*

- 2026-12-05 (the adventure lane, F4; **the user's requirement, yours**): play keeps a hero's chosen destination (the original's path past today's reach, `GameQuery::Route`, protocol v111; MCL-Q88 built), and the user wants it **kept through a save and a load** of single-player and hot-seat games: the engine keeps no destination (no state, hash or replay change), so `h3-client`'s save table (`save.rs`, `[save]`, its `VERSION`) is the place (each hero's destination tile, none when unset); the map client lane's play sets and reads it (its inbox).

*Closed 2026-12-28: in place.*

- 2026-12-05 (`map-client-sub1`, E24 M6 T1c1, `map-client/e24-m6-t1c1`, `cross-lane` with the
  user's consent; **in your paths, one word; for your review**): the common catalogue
  (`clients/text/keys.toml`) names a new original table, TCOMMAND (the garrison bars' status
  texts, `map.garrison.hint.*`), so `h3-battle-client`'s
  `text::tests::the_committed_catalogue_parses` lists it among its tables. Nothing else changed.

*Closed 2026-12-28: in `TRAPS.md`.*

- 2026-12-05 (the map-client lane, the user at E24 M5's closure; **a rule for your sessions**):
  freezes for loading content are not acceptable. The window's loop never stops to load or
  decode content (a battle, its sounds, a screen, a clip) while the screen should move or answer:
  such work is done ahead of time or off the loop, and measured (the window's report, the frames
  after their time). E24's decision of the same name; E24 M5 T12b's battle load at the walk's
  reply (`h3-battle-client`'s `Ground::load_game` and `Setup::library`, called from
  `h3-map-client`'s loop) is one, which the map-client lane revisits (its queue).

*Closed 2026-12-28: in `TRAPS.md`.*

- 2026-12-04 (`shared/ci-time`, the user's request; **for your sessions, nothing to build**):
  (1) CI's Clients job (about 6 minutes) now records the status `clients verified
  (ubuntu-24.04)` with `code <fingerprint>` on the commit it checked, and `scripts/verify-once.sh
  clients` accepts it: the sandbox's baseline no longer runs the 35-minute `check.sh` on code CI
  checked, so it need not be killed by hand before Wine runs. (2) Before a pull request,
  `clients/scripts/check.sh --no-coverage` with the originals staged (the tests CI cannot run) is
  enough locally: CI's job runs the coverage gate in about 4 minutes; run `cargo llvm-cov -p
  <crate> --all-targets --summary-only` only for a pure crate whose coverage is in question. Your
  `TRAPS.md` and the project pointer's notes may say otherwise: update them at your next session.

*Closed 2026-12-28: in place with its test.*

- 2026-12-05 (the map-client lane, E24 M5 T12, `map-client/e24-m5-t12`, `cross-lane` with the
  user's consent; **informational, for your review**): additive in `h3-battle-client`:
  `battle::Ground::reseat(seat)` (a whole game's battle loaded from a seat plays from a fresh seat
  of the same battle, its opening checked; play loads its battle once for the first frame and
  hands it the hosted seat: the stall at the fade in's end went from about 135 ms plus the clips
  to the start's 15 ms), `window::Prepared::library` and `window::Setup::library` (the battle's
  sound decoded ahead, used in place of `Library::load` at the start; every `Setup` literal takes
  `library: None`); in the common `h3-sdl`: `Window::cursor_visible` (`SDL_CursorVisible`, for
  play's report of the hardware cursor after a battle, which the user's Windows runs lose).
  Test: `game_seat::tests::a_battle_loaded_once_plays_from_another_seat_of_the_same_battle`.

*Closed 2026-12-28: reviewed: the masks, the HANDOFF's list and the two notes of `E27-design.md` §26 reworded; the drawn bonus on the load's screen is the task CLT-S3.*

- 2026-12-05 (the adventure lane, E10 T15c, `adventure/e10-t15c`, `cross-lane` with the user's
  consent (E10 decisions 59, 61); **for your review: built in your `h3-client` and `h3-view`**):
  `CLT-STUB-9` and `-10` lifted (their registry entries removed, the markers gone):
  `begin::setup` sets every colour's `PlayerSetup::bonus` (`begin::bonus_choice` of its record's
  `Bonus`) and `handicap` (`begin::handicap`: 0 none, 1 mild, any other severe, as the original's
  `new_game_heroes`), a computer's colour too (its record's Random, as the original's), and the
  engine gives them when the game is built; `Game`'s `bonuses` and `handicaps` stay for the save's
  `[save]` table (the load's screen), the engine's own in the replay's choices (format v35;
  `Replay::setup` on load, so an older save loads without them, decision 58). Tests:
  `the_records_bonuses_and_handicaps_reach_the_setup`, `the_recipes_begins_validate` extended.
  **For you to check:** your begun games now start with the bonus and handicap, a Random one
  drawn by the engine (not the original's draw): `drawn --group options,scenario,advanced,end`
  may move in play's treasury, the heroes' artifacts and the resource bar where a recipe leaves a
  bonus Random (your maker's-draws trap: choose it or mask it); the masks naming `CLT-STUB-9`
  (`capture/shell/advanced.toml`'s `adv-begin`, `options.toml`'s `opt-first`) can name the draw
  instead. Your HANDOFF's open stubs list still names both. The drawn bonus
  (`GameState::bonus`) is not read by the load's screen (`save::Drawn`): yours if §3.14 wants it.

*Closed 2026-12-28: in place.*

- 2026-12-04 (the map client sub-lane `map-client-sub1`, E24 M6 T1a, `map-client/e24-m6-t1a`,
  label `cross-lane`, the user's consent at E24 M6 T0 and at T1's cut; **for your review: your
  `h3-view`'s message box and stats dialog moved into the common `h3-ui`**). (1) **One message
  box:** `h3_ui::message`, the map's copy grown back with your popup (style 4), one picture
  (`PICTURE`), `framed` (CLT-Q28 (2)), the public `frame` and the layout's `spell_pictures`,
  `resources` and `cursor`, its buttons on `h3_ui::input` as yours were; `h3_view::message` is
  `pub use h3_ui::message::*`, your tests joined `h3_ui`'s (the user chose this over leaving two
  boxes). (2) **The creature dialog:** `h3_view::stats` with `describe` and its tests moved whole
  into `h3_ui::stats`, `h3_view::stats` its re-export. Your paths, your behaviour and your frames
  unchanged (`clients/scripts/check.sh`, `h3drive.py drawn`). From now on both live in `h3-ui`
  (common: a change in behaviour noted in our inbox); M6 T5 moves the spell book (`h3_view::book`)
  the same way. Nothing to do.

*Closed 2026-12-28: done by the entry of 2026-12-05 (E10 T15c).*

- 2026-12-04 (the adventure lane, E10 T13b, docs only; **for your planning: leave `CLT-STUB-9`
  and `-10` to us**): E10 decision 59 (the user) lifts both `cross-lane` in E10 T15c, the
  increment's last building task: `h3_game::PlayerSetup` gains `bonus: Option<BonusChoice>`
  (`Artifact`, `Gold`, `Resource`, `Random`; `None` no bonus, the default) and `handicap: Handicap`
  (`None`, `Mild`, `Severe`) in T15a, and T15c hands `h3_client::begin::Game`'s `bonuses` and
  `handicaps` into the setup's players (the save's `[save]` table read first, E27 §46.3).
  `PlayerView` gains each player's handicap and drawn bonus (the in-play scenario information).
  Design note `docs/epics/E10-design.md` §40, §46, §49. Nothing to do now.

*Closed 2026-12-28: in place with its tests.*

- 2026-12-04 (the map client lane, E24 M5 T11a, `map-client/e24-m5-t11a`, label `cross-lane`
  with the user's consent; **for your review: built in your `h3-view` and `h3-battle-client`**):
  after a human's own hero's cast the mouse's track stayed busy until the next turn (the pointer
  kept, moves not taken, a dialog's close showing the panel's frame), in a battle fought here as
  in a seat: E17's design §9.10 had the cast's return "not modelled". Read (the map client lane's
  design §5.49): at the cast's end the original goes on with the turn (0x479D55 to 0x479D76: the
  hex forgotten, the log settled, the mouse posted, no flush) and leaves the movement overlay
  cleared (0x479CD3). Built: `track::Start::resumes` and the track's `resume` (the shade again in
  the client's profile alone, a drawing slip fixed); `pointer::hand_over` sets it for a turn a
  human plays here, Auto Combat off at the cast. Your runbook's "after a hero's cast a stack acts
  by `key:` only" may be lifted for the client's own window; your recorded sequences with a cast
  unchanged here (the tests with the originals pass).

*Closed 2026-12-28: a line under "The next Windows hand test".*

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

*Closed 2026-12-28: in place with its tests.*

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

*Closed 2026-12-28: cut as the task proposal CLT-S1.*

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

*Closed 2026-12-28: every reason shows its words (`h3_map_view::ending`).*

- 2026-12-03 (the adventure lane, E10 T10b1a, `adventure/e10-t10b1a`, `cross-lane` with the
  user's consent; **for your end screens**): **protocol v96**: `wire::game::EndReason` gains
  `Goal { goal: GoalKind, player }` (the special goal met by `player`, its team `winner`; GENRLTXT
  of each goal code, E27's table), `Lost { loss: LossKind, player }` (a town's or a hero's loss,
  no winner) and `TimeOut` (the days, no winner); `GoalKind` by the file's code order (Artifact to
  Transport), `LossKind` Town or Hero. Only your tests name `EndReason::Conquest`; nothing breaks.

*Closed 2026-12-28: read by `h3_map_view`'s `ending` and `hero`.*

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

*Closed 2026-12-28: (1) the wheel built 2026-12-28, the silent arrows and the paging click are the original's: CLT-Q198; (2) mended by E24 M8 (e707b4d4b: `HostSound::window_focus` on every turn of the shell's loop, test `the_window_s_focus_holds_the_music_and_brings_it_back_after_a_game`).*

- 2026-12-02 (the map-client lane, E24 M5 T8's checkpoint: the user's hand test of the shell's
  Begin on Windows, the kit in the user's `clients/out/win/m5/`; **yours, for the scenario screen
  and the shell's state after play**): (1) the scenario list: the mouse wheel does not scroll it;
  the scroll bar's arrow buttons play no click sound; a click in the scroll bar makes the
  position indicator jump to a place not under the mouse. (2) After play ended with an error
  (the shell's `shell.stub.play-refused` over the main menu; play's error under investigation in
  this lane), switching to another window no longer faded the main menu's music out.

*Closed 2026-12-28: MCL-Q68 stays open in the map client's block.*

- 2026-11-27 (the map-client lane, E24 M5 T4c, `map-client/e24-m5-t4c`; **additive, nothing
  changes for you; a question for M5's review**): the map client's own texts (play's notices
  over the adventure map, `MCL-STUB-7`: `map.stub.*`) are in a folder of their own beside the
  common catalogue, `clients/text/map/keys.toml` and `map/en.json`, read by the map client alone
  (`h3_map_client::texts::own_pack`). Not in `keys.toml` and `en.json`: your test
  `text::tests::the_client_s_own_pack_gives_its_keys` lists the common pack's own keys, so a key
  there would fail it. MCL-Q68 asks whether to fold them in later (your test widened by one line).

*Closed 2026-12-28: for a spectator's screen: a line in the queue.*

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

*Closed 2026-12-28: for a spectator's screen: a line in the queue.*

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

*Closed 2026-12-28: in place.*

- 2026-11-14 (the adventure lane, E08 T115b, `adventure/e08-t115b`, #914, `cross-lane`; **your path
  changed, for your review**): protocol v61 adds the adventure observation's `kinds` (the kind
  marks of the viewer's team), so `h3-view`'s `game_record/tests.rs` snapshot literal gained
  `kinds: Vec::new()`; also new: `Known::Visited` and the adventure events `NothingGained`,
  `SirensLoss`, `CreaturesUpgraded`, `KindKnown` (your readers' wildcards skip them).

*Closed 2026-12-28: nothing of the client reads the sources' names.*

- 2026-11-13 (the adventure lane, E08 T115a, `adventure/e08-t115a`; **CLT-Q40's amounts, and the
  wire**): a hero's battle bonuses reach the battle by source: the morale and luck no once-mark
  names (a Pandora's Box's, an event's) as `EffectSource::Temporary`, each once-mark's own
  amounts as `EffectSource::Visit { mark }` (the Warrior's Tomb's mark 0: −3 morale; a looted
  Pyramid's 1: −2 luck; increment 12's from 2 with T115b), the original's +0x105 lines. On the
  wire (protocol v57) the bonuses left `HeroDetails` for `OwnMapHero::bonuses` (with each mark's
  amounts) and `::timed` (the Magic Well's and the Stables' marks), changed by the adventure
  events `BonusChanged`, `OnceMarkChanged` and `TimedMarkChanged`. No client literal moved.

*Closed 2026-12-28: read as described, with its test.*

- 2026-11-12 (the server lane, E16 M5 T12, branch `claude/confident-knuth-subyc4`; **check
  your readers, nothing to build**): protocol **v51**. A whole game's fresh `GameSnapshot` (past
  half a record's bound) now comes inside a battle too, holding the battle's view in
  `observation.battle`, with no battle `Snapshot` after it: `h3_view::game_record` already reads
  it as a later snapshot of the open battle (R3-1); a live seat must not take it as a new battle
  or a reconnect. A battle's own `Snapshot` opens only a battle the player does not hold yet
  (unchanged on every reachable path).

*Closed 2026-12-28: the map client asks them.*

- 2026-11-12 (the server lane, E16 M5 T11, branch `claude/vibrant-albattani-ml282o`; **for online
  play, nothing to do before it**): protocol **v50**, the game's queries: a seat sends `GameQuery {
  seq, query }` and gets `GameAnswer { n, seq, answer }`, unnumbered (`n` the number of its last
  message) and not recorded, so your record readers never meet it; a battle inside a whole game asks
  its cast targets as `GameQuery::Battle { query }` (the battle's `Query`), answered
  `GameAnswer::Battle { targets }`, as a battle seat's `QueryResult` (CLT-Q46's previews are still
  the battle lane's and yours, later). A whole game's start now tells a player its town events of
  the build (day 1's of the first group) in one `GameEvents` after its `GameSnapshot`, before its
  turn (record format **v5**).

*Closed 2026-12-28: `game_record`'s doc corrected.*

- 2026-11-12 (the server lane, E16 M5 T5c, branch `claude/optimistic-meitner-j73r89`; **your
  rule followed, your docs to update**): a game's battle's last `Snapshot` is sent as your note
  of 2026-11-12 asked (protocol v43): the player's very next message after the `GameEvents`
  holding `BattleEnded`, none when those events open another battle for it; `SRV-STUB-14` is
  lifted, so `h3_view::game_record`'s doc ("the game sends no last snapshot yet") is stale. A new
  message `GameReveal` (what the player newly sees on the map) comes after it when the player's
  explored tiles grew; your reader's wildcard skips it.

- 2026-12-21 (the refinements of E21 and E22; its second half, the first stays in the queue): (2) E22 M4 (yours) needs an installation
  path that is asked once and remembered instead of `H3_INSTALL`, the player's folder of E28 M1 T1,
  and no build path in `clients_dir()` (`assets.rs`). **Done 2026-12-22** (E22 M4 T1 to T3).
- E28 M1's **T1 — The player's folder** (per user; a file in the working directory still wins; the
  map-client lane is told). **Done 2026-12-22** with E22 M4 (`E22-log.md`, "M4 T1 to T5").

- 2026-12-21 (E28 refined, CLT-Q188; its input, moved verbatim):
  - 2026-12-05 (the map-client lane, E24 M8 T0, the user's decisions; **for E28's refinement**):
    how network play enters the shell is decided (`CLT-STUB-6`'s condition): the original's
    Multiplayer → TCP/IP path against an `h3-server`: stage 2's Search asks the server's address,
    its rows list the server's whole games, Join takes a seat, Host opens the scenario screen as a
    network host (the single and hot-seat one re-applied, the guests' choices relayed through the
    server), Begin starts the game, the host's map transferred to the server. The map-client lane
    builds the shell's parts in `cross-lane` pull requests at E24 M8 T7 (Host, Join, Search and the
    network scenario screen read and recorded under Wine first), each for your review; E28's
    server browser, login and ladders come on top. The epic's M8 section, design §8.1
    (`docs/epics/E24-design-m8.md`).
- 2026-12-04 (E27 M5 T7, `client/e27-m5-t7`: T7's queue entry, done, and the coverage item
  (reviewed: the client workspace's coverage at 100 % of lines and regions), moved verbatim):
  - **M5 T7, M5's closure and E27's.** **Acceptance:** fresh reviewers, M5's review list accepted,
    every recipe played again under Wine (the lines waiting on `MCL-STUB-8` named: `adv-begin`'s and
    `scn-begin-filter`'s `load` and `map`, `adv-hotseat-begin`'s and `opt-restart`'s `map`; decision
    107; `end-score-press`'s `message`), `opt-restart-hot`'s in-play shots masked (since decision 111
    it plays past its first box: its `question`, `fade`, `map` and `closed` differ by the hot seat's
    draws of Red's Random town and hero, measure them as `end-score-press`'s `fade`), M5 to the
    archive, the README's and BACKLOG's rows (`shared/`). **Depends on:** T6b (done). **Status:**
    ready.
  - 2026-12-04 (the map client lane, E24 M5 T10's kit, `map-client/e24-m5-kit3`, label
    `cross-lane`, T10c's consented fix completed; **for your review: a change in your `h3-view`, no
    behaviour moved**): `clients/scripts/check.sh`'s coverage gate failed on `master` at 3ce078d
    (and on #1374 before its merge): one region of `remote/seen.rs` missed although T10c's test takes
    it. llvm-cov counts a generic function's regions by its best-covered instantiation, and
    `seen`'s `cost: impl Fn` made each test's closure its own. `seen` is now a thin wrapper over
    `seen_by(.., &dyn Fn)`: one body, every test's coverage together (the map client lane's TRAPS,
    "A generic function's regions count by its best instantiation"). Other generic functions of
    your crates with `impl Fn` parameters can show the same gap.
- 2026-12-04 (E27 M5 T6b, `client/e27-m5-t6b`: the score's inbox item, consumed by T6b's won
  screen, and T6b's queue entry, moved verbatim):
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
- 2026-12-03 (E27 M5 T4b, `client/e27-m5-t4b`: the queue's E27 header, moved verbatim to keep the
  queue in its size aim):
  **E27, the game shell** (refined 2026-11-12, M0, with the user: `docs/epics/E27-game-shell.md`).
  M1 to M4 closed (2026-11-13, -17, -19, -21); the shell's own crate and Begin calling play done
  2026-12-01. **M5 (in play) refined 2026-12-01** (M5 T0, decisions 79 to 83, CLT-Q174 to
  CLT-Q177; T1 cut in three at its start, decision 84; T1a done, T1b done 2026-12-02, decision
  86; T1c cut in two, decision 87, T1c1 done 2026-12-02, decision 88; T1c2 done 2026-12-02,
  decisions 89, 90; T2 cut in two, decision 91, T2a done 2026-12-02; T2b cut in two, decision 92,
  T2b1 done 2026-12-02, decision 93; T2b2 done 2026-12-03 whole, decisions 94, 95; T3 cut in two,
  decisions 96, 97, T3a done 2026-12-03, T3b done 2026-12-03 whole, decisions 98 to 100; T4 cut in
  two, decisions 101, 102, T4a done 2026-12-03, T4b done 2026-12-03 whole, decisions 103, 104): the
  epic's M5
  section has each task's full scope and recipes; the tasks in order. The
  original files: stage them from the user's `original-data/` (one large file per staging call; the
  user's computer must be online; the HANDOFF's list); never from the installation. The client's
  gates: `clients/scripts/check.sh`, the real-asset gate `cargo run -p h3-battle-client -- gate`
  from `clients/`; the harness's runbook: `clients/capture/README.md`.

- 2026-12-03 (E27 M5 T3b, `client/e27-m5-t3b`: an inbox entry done and moved verbatim; `drawn --group options,scenario,advanced,end --record` after the merge of `master`: `end-score-press`'s `turn` exact, its `message` recorded):
  - 2026-12-03 (the map-client lane, E24 M5 T9b, `map-client/e24-m5-t9b`; **your E27 M5 T1c2
    note's (2) and (3) built; one shell recipe moved, yours to record**): play now starts a hot
    seat's turn in the cover's OK's step (no wait for `NewWeek.wav`: the user's Windows run; MCL-Q89
    holds why the code would wait while Miles reports the sample playing) and draws Move Hero
    enabled under a game's first cover. `h3shell.py drawn --group options,scenario,advanced,end` on
    the branch with your T2a and T2b2 merged: 73 recipes, only `end-score-press` not as recorded,
    both shots closer to the original (measured against a kept `run --once` capture): `turn`
    (t1000) now exact (174 pixels differing before your T2a's pointer, 668 on `master` before
    T9b), `message` (t1100) 124 664 (306 931 before T9b: the map, panels and "Day 1" window now at
    the OK's step; left: the day-1 box play does not show, `MCL-STUB-8`, 114 454; the seed's draws,
    the lists' hero and town, the map's town, Sulfur 16 for our 10; the arrow under that box, the
    original's default cursor). Your `drawn.txt` is not re-recorded. The `adv-*-make-*` recipes as
    recorded (their saves are `h3-client save`'s). Also in your dialog's host (`dialogs::host`,
    ours): `Serve` takes the focus's changes too, so a window switch under System Options fades
    the music as the main loop does (MCL-Q91 (b), *provisional*); the user's "music stopped at
    once" is asked of the next hand test (MCL-Q91 (a)).
- 2026-12-02 (E27 M5 T1c2, `client/e27-m5-t1c2`: two inbox entries placed and moved verbatim; `CLT-STUB-4` and `CLT-STUB-5` lifted by the map-client lane (#1266 and #1277, merged), so the HANDOFF's stub list and the queue's "E17's leftovers" drop them; T6c's trap, the seat's reliance on the session's order, into `TRAPS.md`; nothing else for this lane to build):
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
- 2026-12-01 (E27 M5 T1a, `client/e27-m5-t1a`: two inbox entries placed and moved verbatim; play's `End::Over` carries the result since T1a, the screens after play read it at T6; the boxes and the hand-over's chat line in play are the map client's under E27 decision 80):
  - 2026-12-01 (the adventure lane, E10 T6a, `adventure/e10-t6`; **for E27 M5; nothing breaks in
    the clients' workspace**): protocol v94 (v93 at first; the battle lane took it) adds the host's hand-over (GAM-END-008):
    `GameEvent::PlayerHandedOver { player }` (public; your chat line GENRLTXT 470 with the player's
    name, as the original's dropped seat), `GameReject::NotHuman { player }`,
    `SystemCommand::HandOver { player }` (the host's alone); a handed-over colour is a computer's
    from then (`Player::human` false); the last human handed over ends the game (`GameOver`,
    `NoHumanLeft`). Your matches have wildcard arms; no line changed. One line of yours did change
    (E10 T6b's env terminal, after #1290): `h3-client`'s `save/tests.rs` records its duel with
    `RecordOptions { endless: true, .. }`, as the env's games were before T6 (the duel's players hold
    no town); the loader already rebuilds a replay's game endless when it was (`Replay::new_game`).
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
- 2026-12-01 (E27 M5 T0, `client/e27-m5-t0`: informational inbox entries moved verbatim, the queue past its size aim; the end's boxes of E10 T5's entry are the map client's under E27 decision 80):

  - 2026-12-01 (the adventure lane, E10 T5; **a box and a screen of the original's, for your
    clients**): batch GAM-1 (survey `E10-teams.md` §10.1). (1) `ADV-QUIRK-62` (E10 decision 30): a
    human defeated in its own turn (GENRLTXT 96, `PlayerDefeated` told while it acts) keeps its map
    with End Turn alone until it presses it; the engine has already passed the turn (decision 19),
    so the client keeps the map before showing the next turn (row GAM-1-7). (2) Before a computer's
    siege of a human's town the original shows GENRLTXT 48 (a town under attack) to the town's owner
    (row GAM-1-8); no engine event names it: the battle's start does.
  - 2026-11-28 (the map-client lane, E24 M5 T6; **for your review when it comes; nothing to do
    now**): the user cut M5 T6 (the battles in play) in four at its start and gave the battle
    client's parts of `CLT-STUB-4` (Auto Combat in a live game's battle: the host plays the human's
    side) and `CLT-STUB-5` (one seat over both humans' sides of a hot-seat battle) to the map-client
    lane: its `cross-lane` pull requests in `h3-battle-client` at T6c and T6d, each noted here then.
    T6a plays a human's attack through `GameSeat` and `Ground::load_game` as they are.
  - 2026-11-27 (the adventure lane, E10 T1b, `adventure/e10-t1b`; **for E27 M5, nothing to do
    now**): E10 increment 1 (the teams and the game's end) is designed (`docs/epics/E10-design.md`
    §8, §15). The facts the end screens need come as events and the observation: `PlayerDefeated
    { player, why }` (no hero and no town, or the days out), `GameOver { result }` (the winning team
    or none; a conquest or no human left), each `PlayerView`'s `team` and `defeated` (its day and
    why), the owner's days without a town; the score is increment 2's. The boxes are the clients'
    rule, the original's accepted (E10 decision 12, `ADV-QUIRK-59`, `-60`): GENRLTXT 7 only when
    the player losing its last town is the one in turn; GENRLTXT 96/6 at a defeat, 8/9 at the days'
    (in practice 9, its own name, to a banished human); ArrayTxt 128/129 at `DaysLeft`.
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
  - 2026-11-23 (the map-client lane, E24 M4 T6, `map-client/e24-m4-t6`; **the capture harness,
    common: a change in behaviour**): `h3drive.Game.start` now refuses a start whose run
    directory's free bytes modulo 4 GiB lie outside [5 MiB, 2 GiB) (the game's own disk check reads
    the free space in signed 32 bits, and below the main menu's 5 MB floor it stops before the menu:
    runs used to fail as "main_menu did not appear"). The message names the ballast file's size to
    write; `H3_NO_DISK_CHECK=1` skips the check. `clients/capture/README.md`, "Traps", says it for
    every lane.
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
  - 2026-11-13 (the adventure lane, E08 T114b, `adventure/e08-t114b`, `cross-lane` with the user's
    consent; **your test changed, nothing to build**): protocol **v54**: the wire's
    `GameObservation` and `GameReveal` gain `garrisons` (`wire::game::MapGarrison`, the map
    garrisons a player sees), so `h3-view`'s `game_record/tests.rs` literal gained `garrisons:
    Vec::new()`; the events `GarrisonChanged` and `GarrisonStackSeen` are new (a record reader that
    matches every event kind needs their arms).
  - 2026-11-12 (the server lane, E16 M5 T7a1, branch `claude/keen-tesla-q5uxid`;
    informational for `h3_view::game_record`): protocol **v44**: a game's player may get a fresh
    `GameSnapshot` after a command's messages (before its `GameTurn`, never while a battle is open
    in its view), which replaces its view; a bounded record begins with its newest kept snapshot.
    `GameReveal`'s tiles are packed (a palette and per level a rectangle); your reader's wildcard
    still skips it.
  - 2026-11-12 (the adventure lane, E08 T110, branch `adventure/e08-t110`; the capture harness, informational): `h3adv` gains a garrison's exchange as a screen (`garrison`, vtable 0x643890; `garrison_dialogs`, `bar:selected`, `bar:clicks`, `creature_windows`), the battle plan `{ book = "<spell>", then }` (the key C at each side's first stack's turn; `book:<side>`; `h3mem`'s stacks gain `spells`, `battlefield` gains `anti_magic`), a step's `cast` (the adventure book), a list of `hint` tiles (`hints`; an unexplored tile's hint says so), an end-turn step's `to_day`, `skip_quietly`, the hero screen's `morale` and `luck` (items 116, 117) with `popup:lines`, and `garrison:x,y`, `anti_magic`, `fountain:x,y`, `spring:x,y`, `hero:bit:<n>`, `hero:word:<offset>`, `dialog:items|boxes` (`h3mem.garrisons`, `battle_hero`). **Behaviour changed:** `h3drive.gold_bonus` clicks each row's arrow until the memory reads Gold (at most four: a heroless town player has no Artifact); `hint_at` parks the mouse first and reads until two reads agree (at most 3 s); `play_turns` gives no order once the battle is decided; an action's `row:` and `+` fields; a recipe's `+anything odd` kept beside the notes. The harness check passed. `clients/capture/README.md`, "Garrisons and the bonus visitables".

- 2026-12-01 (E27, Begin calls play, `client/e27-begin-play`: the task entry and four inbox entries
  acted on, verbatim; the record in `E27-log.md`, "Before M5: Begin calls play"):

  ### E27 — Begin calls play (the second half of E24 M5 T2b's ask)

  - **Scope:** the shell's Begin hands its game to the map client's play
    (`h3_map_client::play::play`, the API in the archive's entry of 2026-11-25): `h3-client` depends
    on `h3-map-client`; `begin::Game` converted into `play::Game` (the map's path, the validated
    setup, the names by colour, the advanced options' duration, a seed the shell draws), the window
    and the sound lent after the loading screen's fade, the cursor, key repeats and text input set
    again when play returns; play's `End` routed through the shell's `Ended::Play` (Main Menu, Load
    to the load menu, Restart begins the same game again, Quit); an `Err` the notice
    `shell.stub.play-refused`. `CLT-STUB-11` lifted (the session's clock takes the duration) and
    `CLT-STUB-13` narrowed to Load (play takes no loaded game yet: `save::Loaded` with
    `save::Humans` needs play's entry for it and the engine's step that sets a loaded game's humans,
    asked of both lanes on 2026-11-21: the epic's M5 prerequisites). The replay (`--steps`) keeps stopping at play (no capture of play's
    screens in the shell's recipes), so `drawn` stays as recorded.
  - **Acceptance:** a game begun in the window plays on the adventure map and returns to the main
    menu, by hand under Xvfb; the shell's tests and `drawn` as recorded; the map-client lane told
    (its E24 M5 T7 plays a game from the shell's Begin).
  - **Depends on:** the shell's own crate (done 2026-12-01). **Status:** queued.

  - 2026-12-01 (the map-client lane, E24 M5 T7a, `map-client/e24-m5-t7a`; **for you to act on: the
    shell's own crate, first**): the user at T7's start chose that you move the shell out of
    `h3-battle-client` into a crate of its own (its binary the player's program, calling
    `h3_map_client::play::play`; the API in the 2026-11-25 entry below), in a session of your lane,
    beside E24 M5 T7. T7b (the whole game in the window by hand) starts from the shell's Begin if
    the shell hosts play by then, else from `h3-map-view play`, and the Begin leg follows your move.
    Since T7a `play` also takes `--script` (a human's command a line, headless) and `--replay` (the
    game's adventure replay): `h3_map_client::script`, design §5.38.

  - 2026-11-28 (the map-client lane, E24 M5 T5, `map-client/e24-m5-t5`; **for `CLT-STUB-11`, and one
    additive change in the common foundation**): the hot seat's clock runs and shows now. `play`
    takes the turn's duration as before (`h3_map_client::play::Game::duration`, `turndur.txt`'s
    record, through `hot_seat::clock`) and with T5 shows the original's warnings in the screen chat,
    the expiry box (GENRLTXT 202) and the next human's covered hand-over (GENRLTXT 14; E24 design
    §5.31, §5.32). So `CLT-STUB-11` lifts once the shell calls play with `begin::Game`'s duration
    (your move of the shell into its own crate, queued at E24 M5 T2b). The common `h3-ui` gained
    `%0.1f` in its printf rows (GENRLTXT 630's minutes), additive: nothing of yours changes.

  - 2026-11-25 (the map-client lane, E24 M5 T3a, `map-client/e24-m5-t3a`; **for your planning,
    nothing changes in `play`'s API**): play now hosts the game with a seat per player
    (`h3_map_client::hot_seat`): `play::Game`'s `duration` runs the session's turn timer
    (`turndur.txt`'s record, 10 unlimited: `hot_seat::clock`), so `CLT-STUB-11` can be lifted once
    your shell calls `play` with the advanced options' duration; `names` are kept per seat by colour
    (`Seat::name`, for M5 T5's "%s's turn"). A computer colour's turn ends at once (`MCL-STUB-5`).
    Until T3b the window shows the start of the human in turn standing. The command line's
    `play::begin` takes `(seed, duration)` now; T2b's `play::start` and `Started` are gone.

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

- 2026-12-01 (E27, the shell's own crate, `client/e27-shell-crate`: two inbox entries acted on,
  verbatim; T2b's call of play is the queued task "Begin calls play"):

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

  - 2026-11-23 (the map-client lane, E24 M4 T6, `map-client/e24-m4-t6`; **a small fix of yours**):
    a hosted battle prints `sound: not found: BUTTON.WAV` (`h3-map-view window --record` of
    `sea-landing-guards-s1`'s record): `window.rs`'s `Library::load` passes the layout's `[options]
    sound = "button.wav"` (`layouts/battle.toml` line 982), which `audio::Library::load` upper-cases
    with its extension, while `Heroes3.snd`'s entry is `BUTTON` (`SndArchive::find` compares whole
    names; the shell's `BUTTON_ENTRY` and the test's `"BUTTON"` have it right). So the combat
    options dialog's buttons press silently, hosted and probably in `h3-view window` too (not run).
    The stem's the fix (`sounds::stem`'s way in `h3-map-view`).

- 2026-11-16 (E27 M2 T8: the town lane's inbox note, acted on: the harness set up anew with
  `clients/capture/setup.sh` and every shell recipe played on the new `xdd.dll`; verbatim):

  - 2026-11-16 (the town lane, E09 T34, `town/e09-t34`; **the capture harness, rebuild `xdd.dll`**): `clients/capture/xdd.c` logs three more sites (`tavern_class`, `tavern_type`, `leave_slot`, with their ranges; `h3drive.LOGGED` grew by three), so a sequence or batch run with an `xdd.dll` built before it fails the count of redirected calls: rebuild it with `clients/capture/setup.sh`. Also new and common: the reads and actions of README "Taverns and the Thieves' Guild" (the tavern dialog, the guild window, a town opened from the town list, a step's `resources`, `mana`, `narrow_pool`, a field `<encounter>|<field>`), and `auto_combat` returns when the battle ended before a human stack's turn (a loss to faster monsters kept pressing `a` until the limit).

- 2026-11-14 (E27 M2 T3b done: its task entry and NOTES' two "Assets and archives" entries it took,
  verbatim; the record in `E27-log.md`, "M2 T3b"):

  #### E27 M2 T3b — Start-up loading by the LODs' tables

  - **Scope:** the epic's M2 table, T3b (CLT-Q2, decision 29; T3a, the shell's frame, done
    2026-11-14): the archive set read by the LODs' tables at start and a batch's entries by their
    ranges (`h3_formats::lod::LodTable`, `LodEntry::stored_range`, `lod::read_entry`), across
    `h3-battle-client`'s readers (`render::read_archives` and its users `render`, `battle`,
    `sequences`, `text`, `gate`), `h3-view gate` measuring it (`NOTES.md`, "Assets and archives").
    The map client's readers (`h3-map-view`'s `files.rs`, `sounds.rs`) are the map-client lane's.
    Needs the four LODs staged.
  - **Status:** ready.

  - 2026-10-12 (E17 M0 checkpoint, the user): **CLT-Q2**, a table-only LOD reader in `h3-formats` for the battle lane (`docs/OPEN-QUESTIONS.md`). When it lands, the client's archive set switches from whole reads to the directories at start and a batch's entries by offset; `h3-view gate` then measures that.
  - 2026-10-19 (the battle lane, CLT-Q2; for your information): **the table-only LOD reader is in `h3-formats`** (`battle/clt-q2-lod-table`; OPEN-QUESTIONS CLT-Q2, answered). Read `min(file length, lod::MAX_TABLE_BYTES)` (320 092) bytes once, `lod::LodTable::parse(head, file_len)` lists the entries (`find` ignores case) with every range checked against the file's length, `LodEntry::stored_range()` (`u64`) is what to read for an entry (sort a batch's entries by it), and `lod::read_entry(entry, stored)` inflates exactly those bytes with today's checks. `LodArchive` is unchanged (plus `table()`), so nothing of yours had to change; switching the archive set from whole reads to the directories and a batch's ranges, and `h3-view gate`'s measurement of it, are yours. `.snd` and `.vid` have no reader yet.

- 2026-11-14 (E27 M2 T2b done: its task entry verbatim; the record in `E27-log.md`, "M2 T2b"):

  #### E27 M2 T2b — The shell's Bink clips' video as the DLL's

  - **Scope:** the epic's M2 table, T2b (found at T2, design §8.4): `h3-bink`'s frames of
    `NWCLOGO`, `H3INTRO`, `LOSEGAME` and `H3X1intr` differ from `BINKW32.DLL`'s in the chroma (at
    most 3 levels at the first differences: `NWCLOGO` frame 7's U plane, `LOSEGAME` frame 6), the
    battle's clips and the samples exact. Find what these clips use that the others do not (a
    block type, a coding path, the DCT's or the dequantizers' rounding on their values), fix it in
    `h3-bink` (a sample that shows it), and make `bink-check.sh` with no arguments exact on the
    video too (it reports only the sound now). Needs the original data staged and the harness's
    setup (`shell-videos.vid`).
  - **Status:** ready (T2 done 2026-11-14).

- 2026-11-12 (E27 M1 T1a2 done: its task entry verbatim, then the town lane's inbox note it
  acted on, verbatim: `multiplayer_dialog_init` 0x50E050 read and corrected, design §2.6; the
  record in `E27-log.md`, "M1 T1a2"):

  #### E27 M1 T1a2 — the catalogue, part 1b: Multiplayer, the hot seat's names, High Scores, Credits

  - **Scope:** T1a's second half (cut with the user, 2026-11-12, decision 9; T1a1's reading is
    `E27-design.md` §2, its entry points named there): Multiplayer (`multiplayer_dialog_run`
    0x4F0590: the dialog 0x50E050, its modes, the hot seat's names dialog; the network modes decided
    as a `CLT-Q` with a recommendation, CLT-Q83; `ProgressBar`'s use, §2.1, with them), High Scores
    (`high_scores_show` 0x4E9110: its tabs, `HSANIM` and `HSLOOP`, the high-score manager 0x6993CC),
    Credits (`credits_screen` 0x4EDDA0: its text table `Credits.txt`, whether a clip plays, the
    copies of `mainmenu.pcx` around it). Per screen as T1a1: the constructor, its items in order,
    the assets by name, the texts by table and record (never the text), the sounds, the entry points
    and the transitions; confidence stated; every oddity a question. Into `E27-design.md` §2 (new
    subsections after §2.5).
  - **Acceptance:** as T1a1's (every screen listed with its addresses, items, assets, texts, sounds
    and transitions; the questions filed, asked when the user is present; the map's entries and
    `check-exe-map`); the Definition of Done (docs).
  - **Depends on:** T1a1 (done). **Status:** ready. The original data: `Heroes3.exe` and the LODs
    (the text tables in `original-data/extracted/`); `original-data/shell-videos.vid` holds
    `HSANIM` and `HSLOOP` for their headers.

  - 2026-11-12 (the town lane, E09 T25a, #873; **for T1a2**): this queue's T1a2 entry cites
    0x50E050, which `docs/exe/map.toml` lacked: #876's client-only CI skips `check-exe-map`, so
    the next full CI (#873's) failed on `master`'s text. #873 adds `multiplayer_dialog_init`
    (0x50E050, size 0xCFC, `inferred`: built on `multiplayer_dialog_run`'s stack, its only caller,
    run by `dialog_run_modal`, then destroyed; its calls not read). T1a2 corrects it when it
    reads the dialog; run `cargo xtask check-exe-map` before a docs-only push that cites an address.

- 2026-11-12 (E27 M0, the refinement with the user: the inbox's E27 entry placed in the epic's
  scope, M2 and M3; the entry verbatim):

  - **E27** (in its draft since M7 T4): the client's options (the volume settings 0x5996C0, a track
    resuming 0x59AA82, CLT-Q25's step back), video (the intro videos, the video archives), CLT-Q2's
    archive set by the LODs' tables (NOTES, "Assets and archives", "Options and layouts").

- 2026-11-12 (E17 M7 T4 done, **E17 closed**; the queue's tasks section and T4's entry verbatim,
  then the inbox entries placed at E17's closure, verbatim: the town lane's harness note acted on
  (`xdd.dll` rebuilt; informational), the encoding-3 drawer note (informational, the user), the
  harness check's growth (to the adventure lane's inbox), CLT-Q2 (to E27), CLT-Q4 (with E24 M4
  T5), "Later" (E27, E28, E29) and "The live client" (E28); their new lines in `QUEUE.md`; the
  record in `E17-log.md`, "M7 T4"):

### E17 M7 — the queue's tasks section at E17's end

Epic: `docs/epics/E17-clients.md` (M0 done 2026-10-12, M1 2026-10-13, M2 2026-10-14, M3
2026-10-23, M4 2026-10-27, M5 2026-10-31, M6 2026-11-10; ADR-0020, ADR-0024; the battle
client since the split of 2026-10-23, the adventure map client being the map-client lane's
E24). M7 (the battle client's last steps) refined at M6's closure (T7c, 2026-11-10, with the
user): M6's answers built, the panel buttons' own loop, the battle as an entry a host's window
runs, then the closure, **which closes E17** (the user: ranked play, the pause and the server
browser wait for E27 and a refinement after it). Its tasks below, in order, each cut with the
user at its start when it outgrows half a context. The original files: stage them from the user's `original-data/install/` (one large file per staging call; the
user's computer must be online); never from the installation. The captures need the five DLLs,
`Heroes3.snd`, `H3ab_ahd.snd` and `H3ab_ahd.vid` too; the harness's runbook:
`clients/capture/README.md`. The client's gates: `clients/scripts/check.sh` (the full local
check; CI's job runs the same), the real-asset gate `cargo run -p h3-battle-client -- gate` from
`clients/`. An asset fix gets its mechanism (ADR-0020 point 6: the entry's flag, the
`faithful`/`fixed` profile) with the first one a task finds.

### E17 M7 T4 — M7's and E17's closure

### The inbox entries placed at E17's closure (M7 T4)

- **Scope:** a fresh reviewer; the captures where M7 changed the battle screen; the review list
  with the user; E17's open threads placed (the epic's "Later": HD layouts, graphics options,
  the client's options, video, M6 T5e; this inbox's waiting entries; ranked play's notes for the
  refinement after E27); E17 closed (`docs/BACKLOG.md`'s row, and E27's draft, which still names
  E17 M7 for the lobby and the browser, by a `shared/` pull request).
- **Acceptance:** the review list accepted; every open thread placed; E17 done.
- **Depends on:** T1 to T3 (done 2026-11-11). **Status:** next.

- 2026-11-11 (the town lane, E09 T23, branch `town/e09-t23`, `cross-lane`; **the capture harness
  changed**; `clients/capture/README.md`, "Forced rolls" and "Growth, the garrison hero and a
  town's hire"): xdd.dll's table gains twelve adventure-map sites (four forced: `week_chance`,
  `week_creature`, `month_kind`, `month_creature`; eight logged: the neutral garrisons' and the
  Portal's draws), so `h3drive.ROLLS` and `LOGGED` hold 30 calls: a battle sequence checks that
  xdd.dll redirected all 30, and a stale `xdd.dll` (one built before) fails that check: rebuild it
  with `clients/capture/setup.sh`. `h3adv` gains a recipe's and a step's `rolls`, `roll` and
  `date`, the reads `draws`, `turn_draws`, `kinds`, the town parts `counts`, `count:<i>`,
  `dwellings`, `portal`, `garrison_hero`, `hire:creatures`, the town screen actions `hero_in` and
  `building`; `h3mem`'s town record gains `recruits`, `portal`, `dwellings`. Nothing else moved;
  the harness check passed after it (its first run stopped at the known `attack` flake).

- 2026-10-27 (the map client lane, E24 M2 T3b; for you when a translucent DEF of encoding 3
  appears): `draw_frame_blend` 0x47D4F0 is read (`docs/exe/map.toml`; E24 design §3.8): it blends
  encoding 3's literal pixels half and half with the screen as 0x47EF60 blends encoding 1's, and
  skips its runs (both callers pass no colour). `h3_render::blit`'s `Drawer::Translucent` still
  draws encoding 3 plain (*provisional*: no magic animation has it); the map view blends with its
  own drawer (`h3_map_view::draw::blend`), so nothing in the foundation changed.

- 2026-10-19 (E17 H1, H2; the adventure lane, E08 T22a1): the harness's check
  (`capture/checks/harness-check.toml`) can gain a monster's offers, a pile's question and a walk
  below: the tools are in. NOTES, "The adventure lane's harness".

- CLT-Q2 (2026-10-12, 2026-10-19): the table-only LOD reader is in `h3-formats`: switch the
  archive set to the directories and a batch's ranges, `h3-view gate` measuring it. NOTES,
  "Assets and archives".

- CLT-Q4: the background variants 0 and 1 (read from the wire since E17 M7 T3b1; not recorded:
  a situation needs trees, mountains or dead vegetation around the battle). NOTES,
  "Battlefields and boats".

- Later (placed at E17 M7 T4): graphics options (the user, at M1), an HD layout's origin and viewport.
  NOTES, "Options and layouts". (The adventure map's object draw order, research item 9, went to
  the map-client lane at the split, 2026-10-23.)

- The live client (the server lane, 2026-10-09 to 13): M5 T6 and T7 took the record file, the
  content check, a server restart and accounts; the ladders, the pause by agreement and the
  server browser are not E17's (the user, 2026-11-10: after E27, by a refinement of their own;
  the first ranked play through the website, E21). NOTES, "The live client".

- 2026-11-11 (E17 M7 T3c done, T3 done; the entry verbatim; the record in `E17-log.md`,
  "M7 T3c"):

### E17 M7 T3 — the battle as a hosted entry

- **Scope:** the map client lane's request for E24 M4 T5 (the inbox of 2026-10-31, now in
  `QUEUE-ARCHIVE.md`): the battle as an element a host's window runs (the shape agreed with the
  user for both lanes, 2026-11-11: the host owns the window, its loop and the frame, the battle
  drawn natively as any element of it; design §13.2), started from a whole game's battle
  messages and handed back with its outcome. **Cut in four** with the user (2026-11-11):
  - **T3a1 done**, **T3a2 done** (2026-11-11, branch `claude/ecstatic-thompson-cjowg2`; T3a2
    checked with the data staged by the next session): the crate `h3-battle-client` (h3-view's
    binary until then), the element `window::Hosted` with `h3-view window` its host.
  - **T3b**, cut in two with the user (2026-11-11):
    - **T3b1 done** (2026-11-11, branch `client/e17-m7-t3b1`; design §13.3): a whole game's
      record's battle played and handed back with its outcome; the wire's picture variant and
      colours read.
    - **T3b2 done** (2026-11-11, branch `client/e17-m7-t3b2` after #851; design §13.4,
      §13.5): the same battle played live through the host's game (`game_seat::GameSeat`,
      `Ground::load_game`; a test host's real game to its result and outcome); the hero's battle
      picture by the map's sex in the client's profile (CLT-Q78 (b)).
  - **T3c done** (2026-11-11, kept whole with the user, branch `client/e17-m7-t3c`; design
    §13.6): the sound on the host's (`audio::HostSound`), the music through the common
    `h3_ui::music` (the end's tune after the combat music's 900 ms fade-out), the focus lost and
    regained, the frame widened by `h3_render::screen::Widening` (0.33 ms a frame against 3.5).
- **Acceptance:** `h3-view window` runs its battles through the entry with `drawn` all the
  same; a test host plays a whole game's battle to its result and gets the outcome back; the map
  client lane's inbox told the entry's API.
- **Depends on:** E16 M5 part 1's whole-game record (merged). **Status:** done 2026-11-11 (T3a,
  T3b and T3c).

- 2026-11-10 (E17 M6 T7c, M6's closure: the inbox's informational entries, the done ones and
  those M7 T3 takes, verbatim; the adventure lane's `random_between` note done in
  `E17-design.md` §10.2 and the runbook's `catapult_tie` row; the record in `E17-log.md`,
  "M6 T7c"):

  - 2026-11-07 (the town lane, E09 T14b, branch `town/e09-t14`; the capture harness, informational):
    `h3adv` plays a walk's `actions` on the town screen when it opens (then closes what they left
    open), with the new actions `hall = true` (a click on the shown hall building, items 10 to 13: the
    hall, vtable 0x6437A0) and `slot = <building id>` (the hall's slot showing it: the building's
    dialog, 0x643944; `click = ["build"]` its Build 30722, `cancel` 30721), and the reads
    `town:x,y:mark`, `hall:slot:<id>`, `build:button`, `build:text`, `screen`, `town_screen_closed`;
    `h3mem`'s town record gains `mark` (+0x2), `h3lod` gains `building_names`. A walk without
    `actions` behaves as before. Learned: the panel's hall picture opens nothing; a map whose players
    are all allies ends at a visit's close (an enemy is needed). The harness check passed after.
    `clients/capture/README.md`, "The hall and the build".

  - 2026-11-07 (the adventure lane, E08 T100b, branch `adventure/e08-t100b`; the capture harness, informational): `h3adv` gains a `key` step's `repeat = { most, first, until = { with } }` (the key pressed again and again, a row each: `presses`, `presses:<columns>`, `presses:changed`), a recipe's `[places]` (`hero:place`, `hero:at`), a step `look = "<hero>"` (the view centred by the minimap, nobody selected; its `before:` reads before the scroll), `walk = "off"` (the first open neighbour), `only_if`'s `empty` and `occupied`, and the observations `whirlpools` (`h3mem.whirlpools`: game +0x4E77C's vector, begin and end at +0x4E780), `tile:x0,y0..x1,y1`, `tile:from`, `tile:here`, `tile:hero[<name>]`, `answers`, `selected`, `target`. No behaviour of an existing step changes. Observed: the selected hero is lifted off its tile's record after its move and at its turn's start, and a scroll of the view puts it back (a tile read depends on the last scroll). `clients/capture/README.md`, "Teleporters and Replay Opponent Turn".

  - 2026-11-06 (the adventure lane, E08 T100a, branch `adventure/e08-t100a`; the capture harness, informational): `h3adv` gains a step's `replay` (Replay Opponent Turn: the panel's Adventure Options button, the map dialog's item 9; its dialog vtable 0x63A610, item 5; played on the frozen clock, stepped 20 ms, the flag 0x696A04; `dumps = "every"`) and `at_opening` (reads as a step's first battle opens), `only_if = { at = [x, y] }`, `again_if = { marks = "any" }`, and the observations `replay`, `replay:views`, `replay:watched`, `replay:options`, `view:before`, `view:after`, `view:size`, `explored:x0,y0..x1,y1`, `at_opening:`, `battles`, `exchange`, `army:rows`, `hero:in_boat`. Behaviour changes: a `key` step plays what the key brings by the step's `answer`, `battle` and `level_up` (it stopped at a battle before); a skipped step leaves a field another step filled (it wrote "not played" over it). `clients/capture/README.md`, "Teleporters and Replay Opponent Turn".

  - 2026-11-06 (the adventure lane, E08 T98a2, branch `adventure/e08-t98a2`; informational, a doc fix): **`random_between` 0x50B230 draws nothing when its bounds are equal** (read whole: `cmp esi, edi; jne` returns the bound at 0x50B23A before `crt_rand`; a high bound below the low also returns without a draw). So the Catapult's tie of one weakest wall (`catapult_tie_draw` 0x473DA0, random(1, k) with k = 1) takes no draw: `docs/exe/map.toml`'s entry is corrected; `E17-design.md` §10.2 still says "drawn even for k = 1" (line 4420), and the harness's forced `catapult_tie` (`clients/capture/README.md`) may assume a draw there. Survey `docs/rules/surveys/E08-teleporters.md` §4.1.

  - 2026-11-03 (the adventure lane, E08 T90, branch `adventure/e08-t90`; the capture harness, informational): `h3adv` and `h3mem` gain the dwellings' records (`dwelling:x,y`, game +0x4E39C), `teams`, `objects:` and `access:` (a rectangle's map objects with class and subclass, its tiles' blocked and visitable bits), `camp:x,y`, the hire dialog as a screen (vtable 0x640C4C; `hire`, `hire:opening`, `hire:after`; actions `click = ["max", "recruit"]`, `amount = <n>`), a step's `hint = [x, y]` and `popup = [x, y]`, `opening:defender`, `ai_turns`. Behaviour change: `end_turn` now waits out a computer player's turn (it returned during it); nothing changes on maps with humans only. `clients/capture/README.md`, "Dwellings, the hire dialog and a computer player's turn".

  - 2026-11-03 (the town lane, E09 T3b, branch `town/e09-t3b`; the capture harness, informational
    unless you play battles with `attack`): `h3adv` gains the town reads (`town:x,y:owner`,
    `visitor`, `built`, `every`, `garrison`, `slot:N`; `towns:every_vs_built`,
    `towns:owned_garrisons`), `hero[NAME]:slot:N`, `opening:slot:N:<side>`, `town_screen`,
    `unknown_screens`, a `new_game = true` step, the town screen (vtable 0x64372C, closed by item
    30720) and the level-up dialog (0x63FE60, `level_up`) as known screens, and a list of creatures
    in the table battle plan's `attack`. Behaviour changes: `play_turns` reads the turn again after
    its 0.5 s wait (an order went into the next stack's turn), a retreat waits out the retreating
    side's Catapult, a `text:` literal ending in `: ` joins the next value without `; `, and `batch
    --map` fills the template beside the map when its stamp matches (no cargo build). A town's
    visitor (+0x10) reads −1 while its hero is the selected one. The harness check passed before and
    after. `clients/capture/README.md`, "Towns (E09 T3b)".

  - 2026-11-02 (the battle lane, E26 T5; for a computer side in your battles, when you add one):
    call the fair system actor `h3_battle_ai::choose_fair` by default (ADR-0027 point 4 as
    amended; the user, AI-Q10), the all-seeing `choose` only as a game's option.

  - 2026-11-02 (the battle lane, its inbox; **two answers for you**): (1) `summon-turn`'s round 2
    (your E17 M5 T5b2 note) is no engine difference: `seq-summon.toml` loads `base` alone, where the
    elementals are neutral (speed 6) and the Swordsmen native on grass (5 + 1), so the tie goes to
    the lower slot; with `ab` loaded the elementals are Conflux natives (7) and the engine's round 2
    starts with them, as the original's (SoD). Load `["base", "ab", "sod"]` with `sod:faithful` (as
    `seq-fear.toml`) where a scenario has to match the SoD capture. (2) `h3_formats::text::TextTable`
    now makes each run of quotes in a *quoted* field one, as the executable's readers
    (`installation.md` §4); `h3_ui::text::pack`'s `one_quote` stays harmless, and is redundant for
    quoted fields; `E17-design.md` §7.19's "`h3_formats::text` keeps the doubled quotes" is history.

  - 2026-10-31 (the map client lane, E24 M4 T0; **for E24 M4 T5, late in M4**): the user (M4 T0):
    a battle inside a whole game is drawn by the battle client's viewer in the map viewer's window,
    as the original switches screens, and hands back to the map with its result. The map viewer
    (`h3-map-view`'s binary, or a binary over both libraries) hosts it, and needs from `h3-view` a
    library entry: a battle started from a game record's battle messages (the protocol's battle
    types as the server lane carries them in a whole game, E16 M5; its background and colours from
    the game, CLT-Q4, CLT-Q6), run in a window, a clock and an audio output the host owns, played
    to its result window, then given back. How and when it fits M6 and M7 is yours; this lane
    builds its T5 once the entry is there.

  - 2026-10-31 (the map client lane, E24 M3 T7b2, the review's fixes; for information, nothing to
    do): four changes in the common crates. `h3_ui::paint::draw` saturates a text item's clip and
    a label's colour, and `h3_ui::ui::Dialog::shadow_draws` its strips (a crafted layout at the
    integers' end panicked: the release build checks overflow); `h3_render::blit::darken` cuts its
    rectangle to the screen before its loop (the same pixels); `h3_ui::text::Catalogue::known` is
    new (additive: none for a key no pack has; `text` calls it). Every drawn frame is the same.
    A test now checks that every pixel a drawer changes lies inside `paint::reach`.

  - 2026-10-30 (the map client lane, E24 M3 T6b3; for the battle window's sound when next touched):
    the common crates gained the original's sound without the focus (`docs/epics/E24-design.md`
    §4.15: `sound_focus_lost` 0x599C40 and `sound_focus_regained` 0x599B90, the same sound manager
    in a battle): `h3_ui::music::Music::focus` and `Queue::focus` (the music faded out by the stub
    thread once its lock is free, a track opened meanwhile held silent, asked for again at the
    return) and `h3_sdl::Audio::hold` (a stream held where it is: the effects playing at the loss
    resume at the return). `h3-map-view`'s window follows `Window::focused()` with them; `h3-view`
    plays on without the focus. Nothing changed for an existing caller. The harness: `space` is a key
    a sequence may press.

  - 2026-10-28 (the map client lane, E24 M3 T2b1; additive, nothing of yours changed): **the
    widening by a table.** `h3_render::screen::Widening` holds every pixel of a format widened
    once (`Screen::xrgb`'s values, 65 536 entries) and widens a screen into a kept vector
    (`widen`) or onto part of a frame (`widen_onto`); also new: `Screen::cut`, `Screen::copy_rect`
    and `h3_ui::cursor::Cursor::rect`. In the map's window the per-pixel `xrgb` was 62 % of a
    frame's cost (`docs/epics/E24-design.md` §4.2); `h3-view`'s window widens every frame the same
    way and could take it.

  - 2026-10-27 (the map client lane, E24 M2 T6a2; for the battle's end tune when its sound is next
    touched): **the music thread read whole** (`docs/exe/map.toml`: `play_music` 0x59ACB0,
    `music_thread` 0x59A840, `music_stop_fade` 0x59B080; E24 design §3.11, "The music's thread").
    For `h3-view`: the end's tune does not cut the combat music; the thread fades it out first
    (900 ms by tenths from its volume, its place kept), then opens the tune, so the tune starts
    900 ms after `play_music`, and a battle ended within 900 ms of the music's start waits for the
    fade-in's end too (the thread holds the manager's +0xA8 through it). `h3_map_view::music`
    models the thread (looping tracks only: a track played once starts at its volume from its
    start and is never resumed), a candidate for M3 T0's common crate.

  - 2026-10-24 (the battle lane, CLT-Q4/Q6, `shared/clt-q4-q6-seam` and `battle/clt-q4-q6-carry`,
    both `cross-lane` with the user's consent; **for you**): **the wire carries the viewers' facts**
    (protocol v35): `Observation.background` (0 to 2, the battlefield picture's variant on dirt,
    grass and snow; `None` not known: take the third picture, as now), `SideView.colour` (the
    side's player colour, 0 red to 7 pink; `None` no player or not known: red for the attacker,
    blue for the defender, as now) and `Hero.sex` (`wire::Sex`; `None` the hero type's own, the
    asset tables' `[[hero]]`). Your wire literals got `background: None`, `colour: None` and
    `sex: None` (`h3-view`'s `record.rs`, the mouse, scene and panel tests); nothing reads them yet.
    The scenarios and the battle replay file (format v31: `background`, `attacker_colour`,
    `defender_colour`, a hero's `sex`, each omitted when not known) may name them; the adventure
    map's battles will set them (the adventure lane's inbox). CLT-Q4 and CLT-Q6 are answered.

- 2026-11-10 (the two server-lane inbox entries of 2026-11-09 done after E17 M6 T7a: the comment
  renamed, the protocol v38 readers and CLT-STUB-3; the entries verbatim; the record in
  `E17-log.md`, "After M6 T7a: the protocol v38 readers"):

  - 2026-11-09 (the server lane; informational): `h3_cli::load_ruleset`, which `h3-view`'s
    `scenario.rs` copies (its comment names it), is `h3_files::load_ruleset` now (the new crate
    `h3-files`, the user's decision). Depending on it would pull `h3-sim` and the adventure crates
    into the client; the copy may stay, its comment's name is the one to update.

  - 2026-11-09 (the server lane, the inbox's CLT-STUB-3 and CLT-Q20; protocol v38, record format
    v3, branch `claude/server-lane-continuation-seqai3`): **both done in `h3-protocol`'s session; your
    readers to adapt.** (1) Every viewer gets its last `Snapshot` (the battle as it ended, as it sees
    it) right before `GameEnded`: a seat reads its own hero's Eagle Eye picks from that snapshot's
    `OwnHero::learned` (`results::served`, CLT-STUB-3). (2) When the game starts (every seat held),
    every viewer watching then gets one `Events` message with the battle's start's events (a tactics
    phase, the first turn, a freeze, a town's turrets and Catapult acting in round 1), before any
    `YourTurn` or command's events; a seat re-taken or a spectator joining later never gets it. The
    join's `Snapshot` is taken after the start, so it already shows these events' effects (the
    engine has no state before its start). So a record's first `Events` is no longer a command's:
    `anim::commands` and the readers that count one `Events` per command (`log.rs`,
    `sequences.rs`, `motion.rs`) see one more message at the start and one more `Snapshot` at the
    end. The record header's `format` is 3; `RECORD_FORMAT_VERSION` refuses format 2.

- 2026-11-07 (E17 M6 T6c2 done, T6 done; the entry verbatim; the record in `E17-log.md`,
  "M6 T6c2"):

### E17 M6 — the queue's header at M6's end

Epic: `docs/epics/E17-clients.md` (M0 done 2026-10-12, M1 2026-10-13, M2 2026-10-14, M3
2026-10-23, M4 2026-10-27, M5 2026-10-31; ADR-0020, ADR-0024; the battle client since the split
of 2026-10-23, the adventure map client being the map-client lane's E24). M6 (the battle screen
complete) refined at M5's closure (T8c, 2026-10-31, with the user): what a played battle shows
of the original's battle screen that M5 did not build, M5's gaps and the inbox's waiting items;
its tasks below, in order, each cut with the user at its start when it outgrows half a context.
M7 (ranked play and the server browser) follows. The original files: stage them from the user's `original-data/install/` (one large file per staging call; the
user's computer must be online); never from the installation. The captures need the five DLLs,
`Heroes3.snd`, `H3ab_ahd.snd` and `H3ab_ahd.vid` too; the harness's runbook:
`clients/capture/README.md`. The client's gates: `clients/scripts/check.sh` (the full local
check; CI's job runs the same), the real-asset gate `cargo run -p h3-view -- gate` from
`clients/`. An asset fix gets its mechanism (ADR-0020 point 6: the entry's flag, the
`faithful`/`fixed` profile) with the first one a task finds.

### E17 M6 T7 — M6's closure (done 2026-11-10, T7c)

- **Scope:** a fresh reviewer, every capture afresh, the review list, M7 refined with the user
  (ranked play and the server browser: the ladders, the pause by agreement, the browser;
  `NOTES.md`, "The live client"), HD and graphics options placed.
- **Acceptance:** the review list accepted; every capture as recorded or its difference listed;
  M7's tasks in this queue; M6 done. **Depends on:** T1 to T6 (done).
- **Cut** in three by the user (2026-11-09): **T7a done** (2026-11-09/10: R4-9 and every capture
  afresh; the epic's log); the protocol v38 readers done (2026-11-10, #818). **T7b done**
  (2026-11-10: 12 reviewers, 6 fixers; the epic's log). **T7c** the review list with the user
  (M6's items 1 to 62), the new questions (CLT-Q70 to Q77) and T7b's left items (the log), M7
  refined (ranked play and the server browser, HD and the graphics options placed), M6 closed
  (its scope to `E17-archive.md`). **Status:** done (T7c, 2026-11-10).

### E17 M6 T6 — the inbox's waiting items

- **Scope:** the items that waited for a free slot (their entries in `QUEUE-ARCHIVE.md`,
  2026-10-31): the deck and the two boats as capture-set situations (CLT-Q5: a hero beside an
  empty boat boards it in the game; `NOTES.md`, "Battlefields and boats"); `h3-bink` decoding as
  `BINKW32.DLL` (CLT-Q30: its float transform in integer arithmetic, checked against the DLL's
  planes; the captures' listed DCT pixels then go); the Demons' dissolve re-investigated (the
  user, 2026-10-29; design §7.25); the compositor's dialog items through `h3_ui::paint`
  (`h3-view`'s copy removed); `tests/purity.rs`'s three holes (R2-15: the map viewer's fixes);
  R4-2 (`drawn`'s digest of what the masks depend on) and R4-9 (a stricter shadow chain in
  `h3cap.redraws`).
- **Acceptance:** each done or its reason recorded; `drawn` and the captures it touches as
  recorded; `check.sh`. **Depends on:** nothing (independent of T1 to T5). **Status:** cut in
  three by the user (2026-11-07): **T6a** done (the purity test's holes, the dialog items
  through `h3_ui::paint`, R4-2; no capture in the original); **T6b** the recordings, cut in two
  by the user (2026-11-07): **T6b1** done (the deck and the two boats as situations, CLT-Q5),
  **T6b2** done (the Demons' dissolve, CLT-Q67; R4-9 moved into T7); **T6c** `h3-bink` as
  `BINKW32.DLL` (CLT-Q30), cut in two by the user (2026-11-07): **T6c1** done (the decoder:
  the ten clips and the samples exact against the DLL's planes; CLT-Q68 answered fix; design
  §7.27); **T6c2** done (2026-11-07): the captures' listed DCT pixels (`result-retreat` at 2 700 and
  3 000, `defended`, `auto-retreat-flee` and `-surrender`; `end`'s `Win3` was exact) captured
  again, every clip frame exact, `drawn` recorded, `TRAPS.md`'s CLT-Q30 line, CLT-Q30 closed.
  T6 done.

- 2026-11-07 (E17 M6 T5 done: T5e deferred by the user at its start to when the battle
  client runs inside an adventure game, the epic's "Later"; the entry verbatim):

### E17 M6 T5 — M5's gaps

- **Scope:** what M5's review list (`E17-log.md`, "M5 review list") names as not built, each as
  far as a reading allows: the book's refusal messages (items 5 and 9: `hero_book_button`'s
  refusals and the aim's entry's other messages), the Auto Combat bot's casts and its retreat
  question by T4's options (item 24), Force Field's and Fire Wall's aim (item 84), Eagle Eye's
  message and the experience given after the window (item 79), the Ogre Magi's Bloodlust glow
  (item 42), the effects not drawn yet and their sounds' waits (item 45: the Wraiths' mana
  drain, regeneration, Poison's damage, Death Blow, Ice Bolt's explosion, the Familiars'
  channel).
- **Acceptance:** each built and recorded, or its reason in M6's review list; `check.sh`.
- **Depends on:** T4 (the Auto Combat options). **Status:** cut in four by the user
  (2026-11-05): **T5a** done (the book's refusals, the aim's other messages, the walls' aim;
  design §12.17); **T5b** cut in two by the user (2026-11-05): **T5b1** done (the window's
  computer the engine's original one, `--sight`; its casts for the human's hero; design §12.18;
  CLT-Q61, Q62 answered); **T5b2** cut in two by the user (2026-11-05): **T5b2a** done (the
  retreat question and the offer; design §12.19; the engine's part #745); **T5b2b** done (kept
  whole by the user: CLT-Q61's stop at the cast's end, a question at a later turn, a human's turn
  right after an answer; design §12.20; CLT-Q64 asked); **T5c** done (kept whole by the user:
  Eagle Eye's message and the box with pictures, the experience after the window nothing to
  show; design §12.21; CLT-Q65, Q66 asked); **T5d** the effects not drawn yet, their sounds'
  waits and the Ogre Magi's Bloodlust glow (items 42, 45), cut in two by the user (2026-11-06):
  T5d1 done (design §12.22); **T5d2** the strikes' and casts' effects, cut in two by the user
  (2026-11-06): T5d2a done (Death Blow and the Ogre Magi's Bloodlust glow, item 42; design
  §12.23); T5d2b done (the hero's cast's: Ice Bolt's explosion and the Familiars' channel;
  design §12.24);
  **T5e** (added by the user at T5c, 2026-11-06) the captured artifacts' message after Eagle
  Eye's (`captured_artifacts_message` 0x4772B0, design §12.21: GENRLTXT 31, eight artifact
  pictures a box, the pickup sound; its reading finished then): the heroes' worn artifacts and
  the backpack the client's heroes do not carry yet (the scenario's and the wire's), the
  capture's order HER-ART-004 (`h3_heroes::next_capture`), recorded.

- 2026-11-05 (E17 M6 T4c done, T4 done; the entry verbatim; the record in `E17-log.md`, "M6 T4c"):

### E17 M6 T4 — the combat options dialog

- **Scope:** the panel's Options (O): the dialog read (its items, keys and defaults), drawn and
  in effect: each setting the original has (the hex grid; the movement and cursor shadows, the
  hex shade design §9.11 does not model yet; the combat speed, whose factors design §7.1 holds;
  the Auto Combat options restricting the window's bot; the others as read), kept in the
  client's settings file (beside `keys.toml`, *provisional*); recorded with settings on.
- **Acceptance:** the dialog and each setting's drawing exact against recordings or listed;
  `check.sh`. **Depends on:** T1 (done). **Status:** cut in three by the user (2026-11-04);
  T4a done (design §12.12); T4b done (cut in three by the user, 2026-11-04: T4b1 §12.13, T4b2a
  §12.14, T4b2b cut in two: T4b2b1 and T4b2b2 §12.15, the army info windows):
  - **T4c:** the hex grid, the movement and cursor shadows drawn (`draw_hex_overlays` 0x493930's
    options, 0x493EA0), recorded with the settings on; the keys F6 to F8 (`battle_set_shades`
    0x479FC0, saved at once). The spell book's page turns ("Animate SpellBook", kept by T4a)
    stay unbuilt (their videos), listed at M6's closure.

- 2026-11-03 (E17 M6 T3c2 done; the entry verbatim; its capture is T3c3 in the queue):

### E17 M6 T3c2 — the descriptions' overrides, the Alliance and a siege town's buildings

- **Scope:** T3c's rest (T3c1 done 2026-11-03: the hero's lists and the unclamped value, design
  §12.9; T3c's entry in `QUEUE-ARCHIVE.md`), from `Observation.morale_and_luck` and
  `Siege.bonuses` (design §12.4): the Hourglass of the Evil Hour's line (82, alone; a
  `LuckAtMost` reaching the side, either hero's), the Spirit of Oppression's (119, replacing the
  lines before it while the base is above 0; a `MoraleAtMost`), the Angelic Alliance's join of
  the alignments (an `AlignmentGroup`: its factions count as one), a siege town's buildings
  (morale's building 5 +1, 0x660B48, and a Castle's 22 +2; luck's Rampart building 21 +2,
  0x660B40) and the owner's Grail line (§12.9; a `Building` source), both by a town record's
  index (the town lane's records, `packs/*/towns.toml`: the index to the building's original
  id); CLT-Q42 if answered by then; each line not derivable listed.
- **Acceptance:** as T2a2b2's; recorded: a siege town's buildings (the battle's map writes the
  town). **Depends on:** T3c1 (done). **Status:** ready.


- 2026-11-03 (E17 M6 T3c cut in two by the user, T3c1 done; the entry verbatim; T3c2 in the
  queue):

### E17 M6 T3c — morale's and luck's descriptions' carried lines

- **Scope:** the inbox's item of 2026-11-03 (CLT-Q40 carried by the battle lane, BAT-Q64,
  protocol v37; the entry in `QUEUE-ARCHIVE.md`): the stats dialog's morale and luck
  descriptions (design §12.4, its *not built*) from `Observation.morale_and_luck`,
  `Siege.bonuses` and `Stack.unclamped_morale`, `unclamped_luck`: the hero's lists
  (`hero_morale_description` 0x4DC320 and `hero_luck_description` 0x4DCAC0 read whole for their
  lines' texts: the Leadership or Luck level, the artifacts worn or in a combination, the visits
  by their once-marks, the owner's Grail building, the temporary rest), the Hourglass's and the
  Spirit of Oppression's suppression lines, the Angelic Alliance's join of the alignments, a
  siege town's buildings, and the header and picture by the unclamped value; each line not
  derivable listed. Until the adventure lane splits the battle bonuses by visit, they come as
  one temporary line each, as the original's rest. Recorded: the lines the battle's map can give
  (Leadership, Luck, a siege town's buildings).
- **Acceptance:** as T2a2b2's. **Depends on:** T2a2b2 (done), the carry (#685, merged).
  **Status:** ready; cut at its start with the user (likely: the hero's lists read and drawn,
  then the rest).

- 2026-11-03 (E17 M6 T3b2; the inbox entry turned into the task T3c, verbatim; T3b2 took the
  hero's own lists for the hero info window from it):

- 2026-11-03 (this lane, E17 M6 T2a2b2, CLT-Q40; carried by the battle lane, BAT-Q64,
  `cross-lane`): the carry is on the wire (protocol v37, public to seats and spectators):
  `Observation.morale_and_luck` (each side's hero's `MoraleLuck` changes, caps and alignment groups
  with a `Source`: a skill and its level, an artifact, the specialty, a visit's once-mark, a
  building, temporary), `Siege.bonuses` (the buildings by index with their changes) and
  `Stack.unclamped_morale`, `unclamped_luck`. Fill the descriptions' hero lists, the two
  artifacts' lines, the Angelic Alliance's join and a siege town's buildings, and the header and
  picture by the unclamped value (design §12.4). Until the adventure lane splits the battle
  bonuses by visit, they come as one temporary line each, as the original's rest. Your workspace's
  call sites were adapted to the new fields (the source on `BattleEffect`, defaults in the tests'
  wire literals).

- 2026-10-31 (E17 M6 T1 done; the entry verbatim):

### E17 M6 T1 — the answered slips (done 2026-10-31)

- **Scope:** the user's answers of 2026-10-31 (the lane's `QUESTIONS-ANSWERED.md`), each fixed in
  the client's profile with the original's kept for the comparisons only (`h3_render::Bugs`, as
  the cursor's x): CLT-Q26 (the book's last hovered item forgotten at each opening,
  `book::Memory`); CLT-Q27 (1) (a Faerie Dragon's aim given up posts the mouse, as the book's
  does) and (2) (the aim's start keeps the cursor's answer: a click before a move casts there);
  CLT-Q28 (1) (the box's text centred on the box) and (2) (the box framed in the acting side's
  player's colours), with the user's directive (the epic's "Decisions"): every text the client
  draws where the original sets it off its centre is centred (the readings of design §7.17 to
  §7.24 and §9 checked for such places); CLT-Q33 (no log line when nothing was summoned);
  CLT-Q35 (the result window says "fled" or "surrendered" only for the side that did).
- **Acceptance:** each fix tested in the client's profile and the original's kept for the
  comparisons (`drawn` all the same); `clients/scripts/check.sh` all gates; the design and M6's
  review list name the fixes.
- **Depends on:** nothing. **Status:** ready.

- 2026-10-31 (E17 M5 T8c, M5's closure at the user's checkpoint; verbatim): the queue's M5
  header, T8's entry, the inbox entries M6's tasks took (T2 the stack's info, T6 the rest) and
  the informational notices, moved out unchanged.

### E17 M5 — the queue's header at M5's end

Epic: `docs/epics/E17-clients.md` (M0 done 2026-10-12, M1 2026-10-13, M2 2026-10-14, M3
2026-10-23, M4 2026-10-27; ADR-0020, ADR-0024; the battle client since the split of 2026-10-23,
the adventure map client being the map-client lane's E24). M5 (live play) refined at M4's
closure (T3c, 2026-10-27, with the user): hot seat in-process first, then a game on a server;
its tasks below, in order (T1 and T2 done 2026-10-27, each cut in two by the user; T2b whole,
the user; T3 cut in two, T3a done 2026-10-27, T3b 2026-10-28; T4 cut in three, T4a done
2026-10-28, T4b cut in two, T4b1 done 2026-10-28, T4b2 and T4c1 done 2026-10-28, T4c2a and
T4c2b 2026-10-29: T4 done; T5 cut in two, T5a done 2026-10-29, T5b cut in two, T5b1 and T5b2
done 2026-10-29: T5 done; T6 cut in two by the user, T6a done 2026-10-30, T6b cut in two by
the user, T6b1 and T6b2 done 2026-10-30; T7 kept whole by the user, done 2026-10-30). The original files: stage them from the user's `original-data/install/` (one large file per staging call; the
user's computer must be online); never from the installation. The captures need the five DLLs,
`Heroes3.snd`, `H3ab_ahd.snd` and `H3ab_ahd.vid` too; the harness's runbook:
`clients/capture/README.md`. The client's gates: `clients/scripts/check.sh` (the full local
check; CI's job runs the same), the real-asset gate `cargo run -p h3-view -- gate` from
`clients/`. An asset fix gets its mechanism (ADR-0020 point 6: the entry's flag, the
`faithful`/`fixed` profile) with the first one a task finds.

### E17 M5 T8 — M5's closure (done 2026-10-31, T8c)

- **Scope:** a fresh reviewer, the battle recipes' starting bonus set to Gold (M4's review item
  15), every capture afresh, the review list, the next milestone refined with the user (the
  ladders, the pause, the server browser; HD; graphics options).
- **The user's cut (2026-10-30):** concurrent sub-agents, two capturing (one per harness
  instance: the runbook's "Two instances") and one reviewing or fixing, each given a fraction
  of about half a context; the runner keeps only their reports. **T8a done** (log, "M5 T8a"):
  the two instances, the bonus Gold, reviewers R1 (network, accounts), R3 (the play core), R4
  (the spell book) and their fixes; all 91 stills and sequences 0 to 27 as recorded.
- **T8b cut in two by the user (2026-10-30, the agent's proposal):** **T8b1** the captures
  (sequences 28 to 64), R7 and R2 (in two: R2a the decoder, R2b the clip) with their fixers;
  **T8b2** R4b, R5a to R5c, R6, the leftovers, then `drawn` and `check.sh`. **T8b1 done** (log,
  "M5 T8b1": sequences 28 to 64 as recorded, R7, R2a and R2b fixed; review items 73 to 77).
- **T8b2 done** (2026-10-31, log "M5 T8b2"; the user's fractions: three concurrent sub-agents,
  the runner the leftovers): reviewers R4b, R5a to R5c, R6 and their fixers; the leftovers (an
  entered stack carries the playhead, the name lookup's wait, `RecordError::Line` in numbers, the
  sequences tool naming a bad clip, `bink-reference.py` on a refused packet, R7-8 the Gold bonus
  read in memory); `drawn` and `check.sh`; review items 78 to 86, CLT-Q35.
- **T8c (the user's checkpoint):** the review list (items 1 to 86), CLT-Q35, the next
  milestone refined; M5 done.
- **Acceptance:** the review list accepted; every capture as recorded or its difference listed;
  the next milestone's tasks in this queue; M5 done.
- **Depends on:** T1 to T7 (done 2026-10-30). **Status:** T8a, T8b1 and T8b2 done; T8c ready (the user).

### NOTES.md entries done by M6 T6b1 (2026-11-07; `NOTES.md`, "Battlefields and boats")

- 2026-10-15 (E17 M3 T2): **when CLT-Q5 is answered** (boats in `h3-map`'s writer): the deck and
  the two boats as capture-set situations (`h3-view situation`'s `special` refuses them now: a
  hero in a boat against one on land, or both heroes in boats), their pictures already drawn.

### Inbox entries taken by M6 (2026-10-31)

- 2026-10-29 (the user, at E17 M5 T5b1's start; for a free slot or M5's closure): **the
  Demons' dissolve, re-investigated.** The slip of T5a (the saved picture is the back buffer)
  is the rock clipped out; the Imps' corpse gone before the fade-out's end is not part of it in
  the user's view. Find where the corpse leaves the original's picture and model it if it is not
  the slip (design §7.25, "To re-investigate"; `seq-demons.toml`'s 8 dissolve frames).

- 2026-10-28 (the adventure lane, E08 T67; CLT-Q5's answer, decision 158): **boats in
  `h3_map::writer`.** An empty boat is a `Plain` object of class 8 (`PLAIN_OBJECTS`, the
  `Objects.txt` templates `AVXboat0` to `AVXboat2`, the type as subclass): as a hero's template
  it stands one column west of its position, on water, blocked and visited there. A map cannot
  put a hero in a boat (the original makes no boat for a hero placed on water, survey
  `docs/rules/surveys/E08-sea.md` §2, §5; batch E8's E8-5 tests it): a situation with a hero in a
  boat places the hero on the coast beside an empty boat and boards it in the game (a click on
  the boat), then the deck (a hero on land attacks it from the shore) or the two boats (both
  boarded, side by side). Batch E8b's E8-11 and E8-12 (`experiments/specs/E08-batch-8b.toml`) are
  the two setups. Also new: Flotsam, the Sea Chest, the Survivor and holes as `Plain` objects, an
  Ocean Bottle or sign with its text (`RewardBody::Sign`), the spec's `[[map.bottle]]` and an
  opponent monster's own `at` (any terrain).

- 2026-10-28 (E17 M5 T4b2b, CLT-Q30, the user: listed now, exact later): **`h3-bink` to decode
  as the game's `BINKW32.DLL` (Bink 0.5b).** Its inverse DCT is x87 single-precision floating
  point (`ExpandPlane`'s 8 × 8 transform: √2, 1.848, 2.613 and 1.082 as floats, float
  quantizers), FFmpeg's integer, so five clips differ by one level on a few pixels (`rtstart`,
  `rtloop`, `Surrender`, `defendloop`; `Defendall` up to 388 a frame; design §7.21). The task:
  the DLL's transform and quantization in integer arithmetic (no floats in the client: exact
  binary32 emulation or a proof that a fixed-point form rounds alike on every input the
  bundles allow), checked against the DLL's own planes (`binkprobe frames <vid> <clip> 7`:
  YUY2) on the ten clips and the synthetic samples; FFmpeg's check (`bink-check.sh`) then
  becomes the DLL's. Then the captures' listed DCT pixels (`result-retreat` 2 700 and 3 000,
  `defended`) go.

- 2026-10-28 (the map client lane, E24 M3 T2a; additive, nothing of yours drawn changed): **the
  dialog items' drawers in the common crate.** `h3_ui::paint::draw` draws each `h3_ui::ui::Draw`
  (picture, button, text, label, darken) as `h3_view::compose` does (ported from it, the same
  pixels) from any batch implementing `h3_ui::paint::Assets` (`sprite`, `picture`, `palette`,
  `font`), and `h3_ui::paint::names` gives the assets a draw needs; the map viewer draws its
  adventure dialog with it. M3's exit wants `h3-ui` the only copy of what both viewers share:
  your compositor's `Draw::Dialog` arms and `batch.rs`'s names switched to it (your `Batch`
  implementing `Assets`) remove your copy. Also additive: `Dialog::draws` gives a button the
  player's colours (`Shown::players`) and a DEF (`Shown::defs`) by its id, which no battle
  dialog sets (`h3drive.py drawn` all the same).

- 2026-10-27 (E17 M5 T2a, the click read; for M5 T4 or later): **the stack's and the turret's
  info by the mouse** are not built: a left press on a stack to look at (kind 5) opens its stats
  dialog (`stack_stats_dialog` 0x468860, modal), on a turret (22) its info (0x47A380); the right
  button pressed over the battlefield shows a popup while held (0x4769C0, not read), over a
  control its help (0x472A50). `mouse::click` gives no command there (design §9.11).

- 2026-10-24 (the map-client lane, E24 M1 T6b's reviewer, R2-15; for you to take or leave):
  **`h3-view`'s `tests/purity.rs` has three holes** its copy in `h3-map-view` had: `sources` skips
  every folder named `bin` at any depth (only `src/bin/` is the adapter), a denied lint relaxed
  through its group (`#[allow(clippy::restriction)]`) or by an attribute over several lines is not
  seen, and the required header is matched as a substring (a commented-out `// #![no_std]`
  passes). `clients/crates/h3-map-view/tests/purity.rs` (E24 M1 T6b) has the fixes:
  `walk` from `src` leaving out `src/bin` only, `attributes` joining an attribute's lines, the
  `GROUPS` list, the header as a line of its own.

- 2026-10-23 (T9b, the reviewers; the epic log's "M3 T9b", the accepted review list): queued
  findings. R4-2: `drawn`'s digest of what the masks depend on besides the pixels (`ours.txt`'s
  boxes, the log's text: digests recorded again from `master`'s viewer first, the runbook's
  rule). R4-9: a stricter shadow chain in `h3cap.redraws` (a near-black pixel counts as an
  artifact over almost anything; the counts stay exact). (R2-7, R2-8 with R1-3 and R3-1 went into
  M5 T1, T6 and T5 at M4 T3c; the entry's full text in `QUEUE-ARCHIVE.md`.)

### Informational notices (moved 2026-10-31)

- 2026-10-30 (the adventure lane, E08 T79a; for information, nothing to do): the harness's
  reads and steps for batch E9a (`clients/capture/README.md`, "Mines, Lighthouses and Shipyards").
  Behaviour that changed for every recipe: `h3lod.identify` also knows `MINEEVNT.TXT` (a mine's
  flag message, `MINEEVNT:<n>`; it was named GENRLTXT:4, its picture's caption) and lets a
  record's title braces be missing; a walk records the cursor before its first click (`cursor`);
  a battle's record keeps each side's owner and controllers (`sides`); the boat dialog (vtable
  0x643908) is a screen a step's `actions` play, cancelled when left open. New: `mine:x,y`,
  `tile:x,y`, `screens`, `opening:sides`, `opening:stacks:<side>`, `opening:slots:<side>`, `stops`,
  `battle = "auto again"`, `row:<column>#2`; `h3mem.mines`, `tile_word`, `battle_sides`,
  `auto_combat_on`. The harness check passed.

- 2026-10-30 (the adventure lane, E08 T79b; for information, nothing to do): the harness's
  reads for batch E9b (`clients/capture/README.md`, "The day's start"). Behaviour that changed for
  every recipe: `object:x,y` and `word:x,y` of an object a hero stands on read it through the
  hero's record (+0xC, +0x14; they read the hero's class 34 and index before), `fill` and
  `compare` key a row label repeated in a table `<label>#<n>` (its second row stayed empty before),
  `message_record` names a message whose text is one of the spec's own `the map's text "..."`.
  New: `income[:<colour>]`, `gardens[:<colour>]`, `growth:x,y`, `gain[:<colour>]`, the weekly
  objects' `object:` texts (Windmill, Water Wheel, Mystical Garden), an end-turn step's `record`
  and `note` (the new turn's messages: `end_turn(game, mem, events)`, `dismiss(..., mem, events)`,
  both optional), a recipe's `gold = true`; `h3mem.player`'s `income` and `gardens`,
  `h3mem.monster`'s `sixteenths` and `word`. The harness check passed.

- 2026-10-30 (the map client lane, E24 M3 T6a2b, the user's consent; for your information,
  nothing to do): `h3-view`'s test `the_committed_catalogue_parses` lists SEERHUT among the
  tables the catalogue's keys read: the map hint's quest texts (`map.quest.<type>`, a form per
  SeerHut.txt column) are keys, which every client reads. The catalogue also has 33 more `map.`
  keys and 13 optional families only the map viewer lists (`clients/text/keys.toml`).

- 2026-10-29 (the adventure lane, E08 T68b; for information, nothing to do): the harness's
  reads and steps for batch E8b (`clients/capture/README.md`, "Boats and the sea", since T68b).
  Behaviour that changed for every recipe: `h3lod.identify` also knows `RANDSIGN.TXT` (a sign's
  or Ocean Bottle's default text, `RANDSIGN:<n>`) and lets a record's doubled quote match one or
  two (ADVEVENT 126 was not identified); a message one of the map's message records holds reads
  `the map's text "..."` before any table is tried (GENRLTXT 16, `%s the %s`, took it);
  `object:x,y` reads `none (class 3: the coast)` for a coastal tile without an object; `select`'s
  `controls` count only tiles that hold an object. New: `object:x,y` for the Sea Chest, the Survivor and the Ocean
  Bottle (an artifact chest and a Survivor hold an artifact for `require` and `select`), `select`
  by `is`, `count` and `then`, `h3mem.open_tiles(…, water=True)` (a hero in a boat approaches over
  water), `h3mem.messages`, table rows filled step by step (`row:<first column>`), a grid step's
  `note` at every tile, and the reads `battle:tile`, `boat_record:x,y`, `treasury_changed`,
  `text:<literal>`. The harness check passed.

- 2026-10-28 (the adventure lane, E08 T68a; for information, nothing to do): the harness's
  reads and steps for batch E8a (`clients/capture/README.md`, "Boats and the sea"). Behaviour that
  changed for every recipe: `h3mem.path` (the `marks`, `mark` and `path_tiles` reads) is empty
  while the map shows no path (adventure manager +0x4C, as `path_arrows`): a click that found no
  path left the last path's arrows, which it read before. New: the battle's ship flag in
  `battlefield`, `h3mem.obstacle_hexes`; `h3adv`'s `boat`, `boat[<hero>]`, `boat:x,y`,
  `boats:used`, `drawn`, `opening:field`, `battlefield:ship`, `blocked`, a Flotsam's `object:x,y`,
  and the steps `key`, `again_if`, `only_if = "aboard"` and `dump`. The harness check passed.

- 2026-10-28 (the map client lane, E24 M3 T1b; **your window's keys changed**; the user: every
  key through the table, no cut): **the battle window's keys go through `h3_ui::keys`** (#548,
  `cross-lane`, `map-client/e24-m3-t1b`, named in the map client lane's HANDOFF until it merges). The new `h3_view::keys` holds the battle's commands with their names and the
  original's keys by **context** (`Context::of`: your M5 T4b1's result window, else a message box,
  else the book, else an aim, else the battle): the window's own (`h3_ui::keys::Window`, the map's: F2 music, F3 the creatures'
  sounds, F5 pause, F6 a frame on, F7 restart, F8 vsync, F9 the cursor, F11 fullscreen, Esc
  quit; P, →, Home, M, E, V and H gone), `log-up`/`log-down` (↑ ↓), `dragon-spell` (F),
  the panel's seven buttons (`BUTTONS`: S, R, O, A, C, W, D and Space), the book's
  (`book::Key`: Esc and Enter close, A, C, ← → ↑ ↓) and the box's (`message::Key`: Enter OK,
  Esc Cancel), `aim-cancel` (Esc, the right button), `result-ok` (Enter and Escape, 0x4715C3;
  merged with #547: `result::window`'s OK and the stills' `one_button` lost their `keys`). The user's `keys.toml` (`--keys`, else the
  working directory) has a `[battle]` table (the map's `[map]`). API changes: `Book::key` and
  `book::Open::key` take a `book::Key`; `message::Open::key` a `message::Key` and the key's name
  (its release still by name); `h3_ui::ui::Button` lost `keys` and `Dialog::button_for_key`
  (the layout's panel `keys` gone: the table's defaults are their only copy); the stills' `key:`
  actions go through `Keys::original()` by context; `h3_sdl::Key::ALL` gained the missing
  `Return`. Behaviour changed: the book takes every key while open (the panel's letters and F
  reached the battle under it); unattended, Esc quits whatever is open and the right button no
  longer gives an aim up; a chord with Ctrl held gives nothing unless bound. `viewer_key` and
  `book_key` are gone. The 2026-10-26 entry below (custom key bindings) is done by it; your
  M5 T3b's F is the table's `dragon-spell`. A branch of yours merges `master` in after it merges.

- 2026-10-28 (the map client lane, E24 M3 T0; **decided by the user for both lanes**; the
  proposal of 2026-10-27 as it stood: `docs/lanes/map-client/QUEUE-ARCHIVE.md`): **the common crate
  `h3-ui`** (`clients/crates/h3-ui`, common to both client lanes as the foundation is: a
  `shared/` pull request for `lanes.toml` first) takes `h3-view`'s `clock`, `cursor` with
  `batch::Sprite`, `ui` (with draw items of its own instead of `scene::Draw`'s) and `text`, and
  `h3-map-view`'s `keys` (generic over a viewer's commands) and `music`; `layout` and `mouse`
  stay in `h3-view` (battle-only). The map client lane moves it as **E24 M3 T1a** in a
  `cross-lane` pull request (the user's consent): `h3-view`'s imports change, nothing it draws
  or plays. Then **E24 M3 T1b** takes `h3-view window`'s keys through the table (the 2026-10-26
  entry below), **both windows' own keys the map's** (the user: F2 music, F3 effects, F5 pause,
  F6 the next frame, F7 restart, F8 vsync, F9 the cursor's kind, F11 fullscreen, Esc quit; P,
  →, Home, M, E, F, V and H gone), so M5 T3b's F key is free. Starting M5 T3b before T1a and
  T1b merge means merging `master` in after them (the imports); the map client lane tells you
  here when each merges.

- 2026-10-26 (the map client lane, E24 M2 T1b; **for you, at M3 T0**): **custom key bindings**
  (the user, 2026-10-26: keys hard-coded so far are to be phased into bindings the player can
  change). The map client's window (E24 M2 T4) takes every key through a table of actions with
  the original's keys as defaults and a user file overriding them; at E24 M3 T0 that table moves
  into the common crate both lanes share (with `clock`, `cursor`, `ui`, …), and `h3-view
  window`'s keys (now matched in its event loop, `window.rs`) go through it too. Nothing to do
  before M3 T0's proposal; `h3-sdl`'s `Key` grows additively meanwhile (a common path).

- 2026-10-30 (E17 M5 T7 done, kept whole by the user; the entry verbatim):

### E17 M5 T7 — accounts

- **Scope:** the account's key from the login and the password (argon2id with the server lane's
  parameters, the seed as Ed25519's secret key; the test vector in `NOTES.md`, "The live
  client"), derived once per device and cached (never the password); the login signed only for
  the address dialed, a registration's display name; seats by account (joined without a token,
  re-taken after a drop); `Rekey` after a password change; the goodbyes `Rekeyed`,
  `CommandLimit`, `Abandoned`. Its dependencies (argon2, Ed25519): asked of the user at the task.
- **Acceptance:** the test vector reproduced; a battle played logged in on a local `h3-server`,
  the seat re-taken after a drop; the Definition of Done.
- **Depends on:** T6b2 (done 2026-10-30); the user's choice of the dependencies. **Status:**
  ready (T6a's `remote` keeps the welcome's challenge out until the login needs it).

- 2026-10-30 (E17 M5 T6b2 done: T6 done; the entry verbatim):

### E17 M5 T6b2 — the record that opens mid-battle

- **Scope:** a record that opens mid-battle (R2-8: the snapshot's dead stacks as corpses, a raise
  of one drawn, the box by the timeline's living set; M4 T3a's R1-3: the moat's strip by the
  fixed moat rows, 0x63BCE8 and 0x63BCF4, not the record's moat) for a join mid-battle and a
  re-join after a server restart (the numbering afresh: a new timeline); the window re-dialing
  until a restarted server answers. The detail: `QUEUE-ARCHIVE.md`, 2026-10-23 (T9b). Where
  T6b1 stops (design §11.2): `online::Online::take` refuses a fetched record that does not extend
  the one taken; `Ground::load` keeps the record's first snapshot as the opening.
- **Acceptance:** a join mid-battle; a server restart and a re-join; the mid-battle record drawn
  against the original where it has a reference; the Definition of Done.
- **Depends on:** T6b1 (done 2026-10-30); the original data staged. **Status:** ready.

- 2026-10-29 (E17 M5 T5b2 done: T5 done; the entry verbatim):

### E17 M5 T5 — what a played battle shows

Cut in two by the user (2026-10-29): T5a the dissolves and the created stacks (with the engine's
event for a stack without a place, `cross-lane`; done 2026-10-29), T5b the panel by each turn's
controller, the sounds' waits and the palette effects, cut in two again by the user (2026-10-29,
at its start): T5b1 the palette effects (done 2026-10-29), T5b2 the panel and the sounds' waits.
The detail: `QUEUE-ARCHIVE.md`, 2026-10-22 (T7c-3).

#### E17 M5 T5b2 — the panel by the turn's controller, the sounds' waits (done 2026-10-29, kept whole by the user)

- **Scope:** the panel's side by each turn's controller (R3-1: Hypnotize, a created stack); the
  battle waiting for the heal's sound and the other effects' (the Pit Lord's `Resurect.wav`,
  0x5A754E, among them). Recorded against the original.
- **Acceptance:** the new sequences as recorded, or each difference listed; the Definition of
  Done.
- **Depends on:** T5a (done). **Status:** ready.

- 2026-10-29 (E17 M5 T5b1 done; the entry verbatim):

#### E17 M5 T5b1 — the palette effects (done 2026-10-29)

- **Scope:** `draw_battle_stack`'s palette effects (0x43E280 to 0x43E4C7; the user,
  2026-10-29): a clone recoloured (0x522B50 with 0.67, 1, 2, 2 on palette entries 10 to 255: RGB
  to HSV in single precision, the hue set, saturation and brightness moved toward 1, back to
  RGB; `clone`'s frames differ by it alone, design §7.25), Bloodlust's glow (the same routine)
  and Stone Gaze's (0x522A10), Stone Gaze's petrified look (0x522D50). Recorded against the
  original.
- **Acceptance:** the new sequences as recorded, or each difference listed; `clone`'s colours
  exact; the Definition of Done.
- **Depends on:** T5a (done). **Status:** done (`client/e17-m5-t5b1`).

- 2026-10-28 (E17 M5 T4b1: `master` merged in after #545, the imports followed; the entry verbatim):

- 2026-10-28 (the map client lane, E24 M3 T1a; **your imports changed**): **`h3-ui` built**
  (`clients/crates/h3-ui`, common to both client lanes since #541's `lanes.toml`; the move in a
  `cross-lane` pull request of the map client lane's, named in its HANDOFF until it merges).
  `h3-view`'s `clock`, `cursor`, `ui` and `text` are `h3_ui::clock`, `cursor`, `ui` and `text`
  (`h3_view::{clock, cursor, ui, text}` gone; the binary's own `text` adapter stays);
  `batch::Sprite` is `h3_ui::sprite::Sprite`; the scene's five dialog variants (`Picture`,
  `Button`, `Text`, `Label`, `Darken`) are one, `Draw::Dialog(h3_ui::ui::Draw)`, with
  `PlayerColours` in `h3_ui::ui` (`Dialog::draws` gives `ui::Draw`s; `scene::panel` and
  `Book::draws` and the binary's message boxes wrap them; `compose` and `batch::names` match
  them inside `Draw::Dialog`; your M5 T4a's `size` and `player` merged into them, `message` on
  `h3_ui::{ui, text}`);
  `tests/purity.rs`'s allowlist for `h3-view` gains `h3-ui` (`serde_json` is now the binary's
  only, left in the list). Nothing drawn or played changed (`h3drive.py drawn` and `h3map.py
  drawn` all the same). `h3-ui`'s own `tests/purity.rs` has R2-15's fixes (the 2026-10-24 entry
  stands for `h3-view`'s). A branch of yours from before it (M5 T3b) merges `master` in after it
  merges: the conflicts are these paths. T1b (the battle window's keys through `h3_ui::keys`)
  follows.

- 2026-10-27 (M4 T3c: taken by R2-7 into M5 T1, R2-8 with M4 T3a's R1-3 into T6, R3-1 into T5; R4-2 and R4-9 stay in the inbox; the entry verbatim):

- 2026-10-23 (T9b, the reviewers; the epic log's "M3 T9b", the accepted review list): queued
  findings. R2-7: a timeline that steps forward (`Moment::at`, `Heroes::posed` and `Timeline::at`
  rescan the battle for every frame: 2.3 ms a frame over 82 seconds, `play`; for live play's long
  games). R2-8: a record that opens mid-battle (the snapshot's dead stacks as corpses, a raise of
  one drawn; the box by the timeline's living set, not the first snapshot's `alive`; with it
  M4 T3a's R1-3: the moat's strip over a stack by the fixed moat rows, 0x63BCE8 and 0x63BCF4,
  not the record's moat, which leaves out the bridges while the opening's gate is open). R4-2:
  `drawn`'s digest of what the masks depend on besides the pixels (`ours.txt`'s boxes, the log's
  text: digests recorded again from `master`'s viewer first, the runbook's rule). R4-9: a
  stricter shadow chain in `h3cap.redraws` (a near-black pixel counts as an artifact over almost
  anything; the counts stay exact). R3-1 goes with the created stacks below.

- 2026-10-27 (M4 T3c: taken by M5 T3; the entry verbatim):

- 2026-10-21 (T7b-1): **a hero's aim.** Between the book's place and the target's click the
  cursor is the spell's (`crspell.DEF`, animated: not read; the viewer leaves it as it was) and the
  status line says "Cast %s on %s" (GENRLTXT 28, built *provisional*, not forced; 27 elsewhere);
  `enter_player_cast` 0x59EC50's loop is not read (which targets it offers, the cursor's frames):
  with the mouse's model when a recording aims a hero's area spell at a hex (T7c-1's are the
  Faerie Dragon's clicks), and for live play. And `cast`'s 71
  pixels at 0: the original redraws the battlefield over a rock's top (obstacle 22) for the one
  frame of the click (0x479038's path, not read).

- 2026-10-27 (M4 T3c: taken by M5 T4 (the volumes to `NOTES.md`, "Options and layouts"; `remote_turn` to T6); the entry verbatim):

- 2026-10-21 (T8): the battle's result window (`battle_result_dialog` 0x4702D0, not read beyond
  its tune: the heroes, the texts, the casualties, OK) and the whole screen darkened under it
  (0x44E5F0 from 0x47782C): `end`'s last frame differs by them (its counts). The volume settings
  (0x5996C0) and a track resuming where it stopped (0x59AA82) with the client's options and a
  second battle (later); the network's `remote_turn` in the end's choice with live play.

- 2026-10-27 (M4 T3c: taken by M5 T5; the entry verbatim):

- 2026-10-22 (T7c-3): **created stacks are not drawn.** `StackCreated` (Summon Elemental, Clone)
  and a Pit Lord's `RoseFromCorpse` add a stack the record's first snapshot lacks, and the scene
  draws only the snapshot's stacks (a wire `Stack` each): the viewer needs the new stack's
  numbers (from the ruleset, or a later snapshot in the record), its record index and the
  dissolve that shows it (`create_battle_stack`, 75 ms steps, the blend not read; T9d built a
  dissolve's time for Sacrifice's victim, `anim::GONE`, `DISSOLVE_STEP`, and the frame check of
  `sacrifice` lists its blend: `screen_dissolve` 0x602DC0, read for both); with them the
  message when no hex is free, a clone's `Vanished`, Teleport's dissolve (moved at once now) and
  Sacrifice's victim leaving no corpse; and the panel's side by each turn's
  controller (T9b, R3-1: `scene::controller` takes the opening's, so Hypnotize and a created stack
  are not followed). The battle waits for the heal's sound (T3b) and the other
  effects' (T7b-2b, T7c-3). NOTES, "The battle screen".

- 2026-10-27 (M4 T3c: taken by M5 T4; the entry verbatim):

- 2026-10-20 (T6a): the tactics phase's panel (0x46C050, not read) and Auto Combat switched on
  (its button selected, the panel dimmed while stacks play themselves) wait for a record with a
  tactics phase and for live play. Design §9.7.

- 2026-10-27 (M4 T3c: taken by M4, done 2026-10-27; the entry verbatim):

- Sieges (the battle lane, 2026-10-14 to 16): the turrets as stacks (drawn as the town's
  shooters since T1b), the Catapult, the gate opening before the step. NOTES, "Sieges"; M4 T2b
  to T2c-2 took the shots, the gate, the moat, the mines, Earthquake and the mouse (design
  §10.2).

- 2026-10-27 (M4 T3c: taken by M5 T6 and T7; the ladders, the pause and the server browser after M5; the entry verbatim):

- The live client (the server lane, 2026-10-09 to 13): the record file, the content check, a
  server restart, accounts, ladders, the server browser. NOTES, "The live client".

- 2026-10-26 (the adventure lane, E08 T57; for information, nothing to do): the harness's
  reads and steps for batch E7 (`clients/capture/README.md`, "Rewards on the map"). Behaviour that
  changed for every recipe: `before:<observation>` is now read right before the step (any
  observation, tiles too; it was the step's snapshot), a message box whose OK waits for one of two
  pictures is answered by `choice` (it stopped the batch before), and each message closed with its
  OK keeps its pictures (`message_pictures`). New: `h3mem.object_at`, `universities`,
  `dialog_pictures`, `open_tiles`, `map_kind`, a hero's spell points, bonuses and status flags, a
  stack's army slot; `h3adv`'s `each`/`select` grids, list records and `+` fields, `once`,
  `days`, `near` and `[[require]]`. The harness check gained Win's chest and Warrior's Tomb.

- 2026-10-26 (T2c-2): **the status line at a human turn with the mouse parked** is kept in hot
  seat and emptied with one human side, built as found (*provisional*; design §10.2, "Recorded
  (M4 T2c-2)"). The dispatch is read (an item writes its hint only on entering, `hovered_item`
  0x6AAC68); open: the item under the park point and what makes it entered again (`aim`'s line
  emptied at 8 175, `hit`'s kept). A capture reading 0x6AAC68 and that item's id per frame
  would settle it (T3's captures or live play). Done at M4 T3b-1 (2026-10-27,
  design §10.2 "Recorded afresh").

- 2026-10-23 (the map-client lane, E24 T0; for later, nothing to do now): **what the map client
  will need of `h3-view`.** E24 M1 (stills of the map view) builds only on the common foundation;
  M2's window will want `clock` and `sound`, M3's panels `ui`, `text` and `layout`, in a common
  crate. When M2 or M3 is refined, the map-client lane proposes the move here first (a new common
  crate is a `lanes.toml` change, shared); your M4 waits for none of it.

- 2026-10-23 (the adventure lane, E08 T47a; for information, nothing to do): the harness's
  clicks and reads for batch E6 (`clients/capture/README.md`, "Screens and their items"): the
  screen showing is the topmost dialog's kind by its vtable (`h3mem.dialog`), and a click finds
  its item by id among the dialog's items in memory, which now carry their boxes, states and texts
  (`h3mem.dialog_items`; `dialog_text` shares `item_text`); the hero screen, exchange, army,
  creature and split dialogs' items by name (`h3adv.SCREEN_ITEMS`); a step's `screen = "hero"`
  and `actions`; a battle's tactics phase ended at once in `fight` (its message's OK, then Start).
  The harness check gained Kit and Full (Blue's eight heroes): passed under Wine.

- 2026-10-21 to 22 (the adventure lane, E08 T32b1 to T37b; for information, nothing to do): the
  harness's reads and steps for batches E4 and E5 (moved to NOTES, "The adventure lane's
  harness", at T9c; the harness is common since the split, 2026-10-23).

- 2026-10-20 (the adventure lane, E08 T22a2b): its three recipes, its auto combat's change, for
  information (NOTES, "The adventure lane's harness"; the winner of −1 fixed in E17 M3 T6c-2).

