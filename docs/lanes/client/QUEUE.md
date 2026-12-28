# Client lane — QUEUE

Pre-refined tasks of the client lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E27, the game shell: done** (2026-12-04, M5 T7; `docs/epics/E27-game-shell.md`, its open
threads in "Placed at the closure"). **Next: E28 M1** (from T2 or T3 on), **E32 M1** beside it or after
it, and what remains of **E22 M4**; E29 (refined
2026-11-30) after E24. The original files: stage them from the user's `original-data/` (one large
file per staging call; the user's computer must be online; the HANDOFF's list); never from the
installation. The client's gates: `clients/scripts/check.sh`, the real-asset gate `cargo run -p
h3-battle-client -- gate` from `clients/`; the harness's runbook: `clients/capture/README.md`.

**E28 M1 — The account and the ladders in the window** (`docs/epics/E28-ranked-play.md`, "M1": each
task's scope in full, with its "Sounds:"; the exit after T7):

- **T2 — The online model, pure** (`h3_view::online`, a headless driver). Synthetic data suffice.
  Status: `ready` (T1, the player's folder, is done with E22 M4).
- **T3 — HotA's lobby scouted** (a table from public pages and the user's screenshots; the user
  picks). No files needed. Status: `ready`.
- **T4 — The look, by stills, then the user.** Needs the user's files. Depends on: T3.
- **T5 — The frame and the login.** Tests synthetic, the look needs the user's files. Depends on: T2,
  T4, and E24 M8 T7c's merge in the same dialog.
- **T6 — Ladders and leaderboards.** As T5. Depends on: T5.
- **T7 — The closure** (a reviewer agent, a hand-test kit, the checkpoint, M2 refined). Depends on: T6.

**E22 M4 — The clients' package** (`docs/epics/E22-packaging-hosting.md`, "M4"; T1 to T5 and T7 built
2026-12-22, `E22-log.md`; no sounds):

- **T6 — The user's Windows machine**: the epic's five steps (the package's zip from
  `packaging/client/archive-client.sh x86_64-pc-windows-gnu`, or from a dry run's artifact `release`), then the
  checkpoint. Needs the user, their installation. Status: `ready`.
- **The renaming**, once the user has chosen the project's name (Q2, whose entry lists what it takes): your part is the
  links' scheme, letters only (`link::SCHEME`), and the player's folder (`folder.rs`; CLT-Q190), with the server lane's
  (its queue). Before the first release, never after. Status: `waiting` (the user).

**E32 M1 — The modern shadow in battle** (`docs/epics/E32-graphics-options.md`, "M1"; no sounds):

- **T1 — The options' home** (`Graphics` to `h3-ui`, `cross-lane`; the option and its key). Synthetic
  data suffice. Status: `ready`.
- **T2 — The look, by stills, then the user.** Needs the user's files. Status: `ready`.
- **T3 — Built** (the soft mask, the coverage plane, the cost measured). Depends on: T1, T2.
- **T4 — The closure.** Depends on: T3.

## Inbox

- 2026-12-23 (`map-client-sub1`, E24 M6, `map-client/e24-m6-start-question`, `cross-lane`, the user's decision at the
  hand test; **done, nothing to do**): the entry below is taken back: `h3-client/src/shell.rs`, `network/begin.rs` and its tests
  are as they were before it (no `asking`, no `Launch::asks`; play called at the fade's black again). The start's
  combination is asked on the map (MCL-Q265 amended, `MCL-QUIRK-100`; design-m6 §6.70).
- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-second`, `cross-lane` with the user's consent of the
  same day, MCL-Q265; **changed in your `h3-client/src/shell.rs`, for your review; done, nothing to do**): a new game's
  artifact bonus that completes a combination asks for its assembly over the loading screen as it stands: the begun game
  is made ready for play as its load ends (its seed drawn then), and where `h3_map_client::play::asks_at_start` says so
  play is called at once, before `Play::loaded` begins the fade (`asking`; design-m6 §6.48).

- 2026-12-23 (the map client lane, E24 M8 T10): a player gets back into a begun game from the Multiplayer dialog's list
  now (its row, JOIN; MCL-Q196): `packaging/client/README.txt` still names `--online` as the only way. `h3-sdl` has
  `Event::Wheel` (the scenario list's wheel can use it).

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

- 2026-12-23 (`map-client-sub1`; **two stubs of the map's that only your battle can lift**, so that they are
  named here both): `MCL-STUB-108`, the map's spell book does not remember the page the battle's was left on,
  nor the battle's the map's (the original's 0x684B40 is one for both, design-m6 §6.22), and `MCL-STUB-125`
  (the entry of 2026-12-22 below).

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
- 2026-12-22 (the ai lane, E31 T7e, AI-Q100; **for your planning with the map-client lane's
  `MCL-STUB-5`; nothing blocks**): the computer player has two variants
  (`h3_game::computer::Variant`): the fair one, the game's default, which plays on what its
  player may know, and the faithful original, a game's option, which reads what the original
  reads, partly through the fog (AI-Q22, decision 3). The shell gives every colour no human holds
  to the computer (`begin.rs`) and names no variant, since the hot seat plays none yet. When it
  does, the option needs a home in the shell (a system option or the scenario's setup: the
  original has neither, so its place is yours and the user's) and in the save, fixed for the
  game's life. `h3-battle-client`'s `--sight` is fair by default already.
- 2026-12-22 (the ai lane, E31 T7d6's fix; **nothing changed in your paths; one question, yours to
  decide with the server and map-client lanes**): a *fought* battle at a jump's exit its player had
  not in sight: `BattleStarted` names the defending hero before any view or event has shown it,
  until the command ends and the view shows it (on `master` too; found by reading, not met in a
  test). The quick battle tells `HeroSighted` first in the same case (E31 T7d6's fix:
  `BattleStart::newly`, `AdventureState::tell_seen`; ADV-FOG-004). The same line before a fought
  battle's start would change the events of human games, so nothing was changed. A client that names
  or draws the enemy hero at the battle's start from its own view would not find it until then. If
  you want it, the adventure lane builds it (the event's owner).

- 2026-12-22 (the map-client lane, E24 M8, the kit `m8a`'s find; **changed in your crate, and one
  thing to take**): `h3-battle-client`'s `net.rs`: on Windows each message waited for the server's next
  frame (up to 15 s), the duels over the wire too; fixed, with a test that fails there with the old
  code (`E24-log-m8.md`, "the first hand test"). **To take:** no CI job runs the clients' tests on
  Windows, where players are; a small `windows-2025` job for `h3-battle-client`'s `net` tests (a CI
  change, `shared/`) would have caught it.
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

- 2026-12-22 (the map-client lane, E24 M8 T8a and T9, `map-client/e24-m8-t8a2`, **#1770**, `cross-lane`
  with the user's consent; **(1) for your review, (2) to fix**): (1) `h3_battle_client`'s
  `GameSeat::ask_again` is new: Auto Combat's question or offer that the host's game already holds
  open is given to a seat taken up inside its battle, which answers it as its own; nothing changes
  for a seat that asked. (2) `h3-smacker/src/build.rs:712` (`video.push(0)`, an empty video) is covered
  only when a random property test draws one, so the 100 % gate can fail on any branch: it needs a
  fixed case.
- 2026-12-22 (the map-client lane, E24 M8 T7b3, `map-client/e24-m8-t7b3`, **#1765**, `cross-lane`
  with the user's consent; **changed in your crates, for your review; nothing to build**):
  `h3_battle_client::net::Connection::sent` (the messages written to the socket, an upload's share
  done) and `h3_view::shell::scenario::Entry::levels` (the map's levels, which the wire's summary
  tells and no screen shows; `maps.rs` fills it). No look or behaviour changed.
- 2026-12-21 (E21's refinement; the ground laid by E22 M4 T4, 2026-12-22): E21 M2 needs `open <link>` on the
  command line (allow a browser's key; play a match by account), refusing a server key other than the
  pinned one; the links' form is E21's, your dialogs over it E28 M3. `h3-client open` takes and checks a
  link and answers "not yet" (`h3-client/src/link.rs`): what gives it work shows the player the server first,
  reads `accounts.txt` and `pins.txt` through `folder::own` alone, never in the working directory, which a
  browser chooses (`docs/06-security.md`), and needs `account` in `h3-client` (only `h3-view` has it).
- 2026-12-21, reworded 2026-12-22 (E28's refinement; E22): the TCP/IP path is built by the map-client lane
  (T7c to T7e, T8b), and `CLT-STUB-6` (`docs/stubs.toml`), narrowed to the other modes, leaves **Online** to E28; it
  needs no stub of its own. **What E28 builds makes the release's texts false**: they say that "Online", accounts and
  ranked play are not there yet (the changelog, `packaging/release/collect.sh`, `packaging/client/README.txt`,
  `crates/h3-server/README.md`). `packaging/tests/test_release.py` names them once the stub's reason no longer has
  Online, or `h3-client` has `account` (which only `h3-view` has today). By hand: the lists around that sentence, and
  `anonymous` in `packaging/server/server.toml`, whose comment says to leave it `true`.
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
- 2026-12-16 (`map-client-sub2`, E24 M7 T8b, `map-client/e24-m7-t8b`; **one for you, one
  informational**): (1) **For you** (the user's hand test of kit `m7a`, part 6): losing the
  window's focus does not fade the music out on the scenario selection screen (the shell). (2) In
  the client foundation, additive: `h3_ui::press` (the press sample's name, `Samples`,
  `input::button_down`), `message::Open` keeping its buttons' samples (`sounds()`), split, recruit
  and the creature dialog's `Modal` passing theirs; the battle client and the shell unchanged. The
  sound ledger `docs/exe/sounds.toml` (shared #1719) names your rows (`battle`, `shell`); one
  `missing`: `music_volume_tail` 0x59961D (the combat track started when the music's volume is
  raised from 0 in a battle).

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

- 2026-12-14 (`map-client-sub2`, E24 M7 T6c4, `map-client/e24-m7-t6c4`; **for information**): the map
  client's `MCL-STUB-8` is narrowed to the game's first day: from day 2 on play shows the map's
  timed events' and the town events' boxes at a human's start (before a single game's start's
  redraw, over a hot seat's cover; design-m7 §7.49), so a play-driven recipe past the first day on
  a map with such events meets a box (Judgement Day's day 8: its timed event). Your references to
  `MCL-STUB-8` (`h3-client`'s `replay_play`, the shell's recipes) are about day 1 and stay right.

- 2026-12-10 (the adventure lane, E12 T17, `adventure/e12-t17`, `cross-lane`; **changed in your
  crate, for your review; nothing to build**): protocol v136's `GameObservation::quests` (the quest
  log): `h3-view`'s `game_record/tests.rs` snapshot literal gained `quests: Vec::new()`. A client
  that folds a record should fold the new `ServerMessage::GameQuests` with `quests_told` (none is
  sent before E12 T19).

- 2026-12-10 (`map-client-sub1`, E24 M6 T5a, `map-client/e24-m6-t5a`, `cross-lane` with the
  user's consent at E24 M6 T0; **in your paths, for your review; nothing to act on**): the
  battle's spell book moved into the common `h3_ui::book`, as E24 M6 T1a's creature dialog did:
  `h3_view::book` is its re-export plus the battle scene's draws as free functions,
  `h3_view::book::draws(open, layout, players, player)` and `cursor_draw(open, layout, point)` in
  place of `Open::draws` and `Open::cursor_draw` (`h3-battle-client`'s `battle.rs` and
  `sequences.rs` follow); `BookLayout` lives in `h3_ui::book` (re-exported by `h3_view::layout`),
  its check and expansion `BookLayout::checked`, which `parse_battle` calls. The battle's
  behaviour and frames unchanged (`h3drive.py drawn`).

- 2026-12-10 (`map-client-sub2`, E24 M7 T6a3, `map-client/e24-m7-t6a3`, `cross-lane`; **for your
  catalogue's test, nothing to act on**): the common catalogue (`clients/text/keys.toml`) names a
  new table, JKTEXT.TXT (`map.town.smith-cost`: the Blacksmith's cost label), so `h3-battle-client`'s
  `text::tests::the_committed_catalogue_parses` lists `JKTEXT` among its tables (one word, the
  user's consent; as T5c1's CASTINFO).

- 2026-12-09 (`map-client-sub2`, E24 M7 T5c1, `map-client/e24-m7-t5c1`, `cross-lane`; **for your
  catalogue's test, nothing to act on**): the common catalogue (`clients/text/keys.toml`) names a
  new table, CastInfo.txt (`map.town.fort-hint`, `map.town.fort-exit`: the fort window's hovers),
  so `h3-battle-client`'s `text::tests::the_committed_catalogue_parses` lists `CASTINFO` among its
  tables (one word, the user's consent; as E24 M7 T4c1's HALLINFO and DWELLING).

- 2026-12-08 (the adventure lane, E12 T9b, `adventure/e12-t9b`, `cross-lane`; **your point
  (4) of E27 M4 T6 built; for your planning, nothing blocks**): `h3_game::SystemCommand::TakeOver
  { player }` (GAM-END-009, E12 decision 37): the host makes a computer's colour human, journaled
  in the save (`system for <player> take-over`, adventure replay format **v38**; protocol v124),
  `PlayerTakenOver` told to every player; refused for a defeated or human player (`Human`). A
  hot-seat save loaded with more names than its humans takes a computer's colour by it (after the
  load's commands); fewer names hand saved humans over with `HandOver` as before. The save's
  replay part reads v38 only (`save.rs` checks the version constant).

- 2026-12-08 (the ai lane, E31 T5c, `ai/e31-t5c`; **for your planning, nothing blocks**): the
  shell's computer players (ADR-0030 point 2's third host) have one host type,
  `h3_sim::computer::Host`: `Host::new(seed, players, &[Seat::Player(colour), …])` (each colour
  with its memory and seat stream; `Seat::Neutral` for the unowned battle sides by the original's
  battle AI), `next(&state, &rules)` the next `(Actor, GameCommand)` of a hosted seat or `None`
  while a human is to move, `restarted(seed)`, `memory(colour)` (a loaded game starts it empty,
  ADR-0030 point 5). The server's computer colours are E31 T5d's (`cross-lane`, AI-Q60); the map
  client's hot seat its own (MCL-STUB-5, told the same).

- 2026-12-08 (`map-client-sub1`, E24 M6 T3c1b, `map-client/e24-m6-t3c1b`; **in the common
  `h3-sdl`, a change in behaviour; for your review, nothing to do**): `h3_sdl::Key::B` added (the
  hero screen's Tactics hotkey; `Key::ALL` 62, its name "B"). The B key reached the window as
  `Key::Other` before: your shell's and battle client's handling of `Key::Other` (a key down that
  stops Auto Combat, a start skipped, `replay_play`'s `untyped`) now sees `Key::B` for it, and a
  replay's typed "b" reaches the edit as the key B. **In your paths, with the user's consent
  (`cross-lane`):** `replay_play/tests.rs`' two literals that named B as a key no `Key` names now
  name G (`type:aG`, `type:Gig_1`).

- 2026-12-07 (the adventure lane, E12 T5, `adventure/e12-t5`; **for your planning, nothing
  blocks**): your E27 M4 T6 point (4), a loaded game's human flags, is answered (ADV-Q71, E12
  decision 37): a host-only `SystemCommand::TakeOver { player }`, the hand-over's reverse (a
  computer colour made human, `PlayerTakenOver` to every player, refused for a defeated or a human
  player), journaled so that the save stays the game's replay; `HandOver` serves the other
  direction. Built as E12 T9b (GAM-END-009, the next protocol version); you are told when it
  merges. A rewritten setup at the load was refused: its daily reads of `human` would not replay.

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

- 2026-12-06 (`map-client-sub1`, E24 M6 T3b2a, `map-client/e24-m6-t3b2a`, `cross-lane` with the
  user's consent; **for your review, nothing to do**): one word in your `h3-battle-client`'s
  `text::tests::the_committed_catalogue_parses`: `HEROSCRN` joins the pinned tables (the map
  viewer's hero screen status texts, the common catalogue's keys `map.hero.hint.*`), as TCOMMAND
  did at E24 M6 T1c1. The battle client loads the keys with the rest; nothing of yours shows them.

- 2026-12-06 (`map-client-sub1`, E24 M6 T3a, `map-client/e24-m6-t3a`, `cross-lane` with the
  user's consent; **for your review, nothing to do**): protocol v114's
  `GameObservation::hero_looks` (the heroes' own names and portraits, public) and
  `HeroFacts::primary`, `morale`, `luck`, `mana_max`: your `h3-view`'s `game_record/tests.rs`
  observation literal gained `hero_looks` so that the workspace builds; nothing of yours reads
  them.

- 2026-12-06 (the map-client lane, E24 M8 T2b2, `map-client/e24-m8-t2b2`, `cross-lane` with
  the user's consent; **for your review, nothing to do**): protocol v113 adds
  `Adventure::pictures` and `AdventureReveal::pictures` (the map's pictures as discovered, empty
  in a game whose host gave none); one literal in your `h3-view`'s `game_record/tests.rs` takes
  `pictures: Default::default()`. `h3_view::game_record` reads them as any field.
- 2026-12-05 (the adventure lane, F4; **the user's requirement, yours**): play keeps a hero's chosen destination (the original's path past today's reach, `GameQuery::Route`, protocol v111; MCL-Q88 built), and the user wants it **kept through a save and a load** of single-player and hot-seat games: the engine keeps no destination (no state, hash or replay change), so `h3-client`'s save table (`save.rs`, `[save]`, its `VERSION`) is the place (each hero's destination tile, none when unset); the map client lane's play sets and reads it (its inbox).
- 2026-12-05 (`map-client-sub1`, E24 M6 T1c1, `map-client/e24-m6-t1c1`, `cross-lane` with the
  user's consent; **in your paths, one word; for your review**): the common catalogue
  (`clients/text/keys.toml`) names a new original table, TCOMMAND (the garrison bars' status
  texts, `map.garrison.hint.*`), so `h3-battle-client`'s
  `text::tests::the_committed_catalogue_parses` lists it among its tables. Nothing else changed.

- 2026-12-05 (the map-client lane, the user at E24 M5's closure; **a rule for your sessions**):
  freezes for loading content are not acceptable. The window's loop never stops to load or
  decode content (a battle, its sounds, a screen, a clip) while the screen should move or answer:
  such work is done ahead of time or off the loop, and measured (the window's report, the frames
  after their time). E24's decision of the same name; E24 M5 T12b's battle load at the walk's
  reply (`h3-battle-client`'s `Ground::load_game` and `Setup::library`, called from
  `h3-map-client`'s loop) is one, which the map-client lane revisits (its queue).

- 2026-12-04 (`shared/ci-time`, the user's request; **for your sessions, nothing to build**):
  (1) CI's Clients job (about 6 minutes) now records the status `clients verified
  (ubuntu-24.04)` with `code <fingerprint>` on the commit it checked, and `scripts/verify-once.sh
  clients` accepts it: the sandbox's baseline no longer runs the 35-minute `check.sh` on code CI
  checked, so it need not be killed by hand before Wine runs. (2) Before a pull request,
  `clients/scripts/check.sh --no-coverage` with the originals staged (the tests CI cannot run) is
  enough locally: CI's job runs the coverage gate in about 4 minutes; run `cargo llvm-cov -p
  <crate> --all-targets --summary-only` only for a pure crate whose coverage is in question. Your
  `TRAPS.md` and the project pointer's notes may say otherwise: update them at your next session.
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

- 2026-12-04 (the adventure lane, E10 T13b, docs only; **for your planning: leave `CLT-STUB-9`
  and `-10` to us**): E10 decision 59 (the user) lifts both `cross-lane` in E10 T15c, the
  increment's last building task: `h3_game::PlayerSetup` gains `bonus: Option<BonusChoice>`
  (`Artifact`, `Gold`, `Resource`, `Random`; `None` no bonus, the default) and `handicap: Handicap`
  (`None`, `Mild`, `Severe`) in T15a, and T15c hands `h3_client::begin::Game`'s `bonuses` and
  `handicaps` into the setup's players (the save's `[save]` table read first, E27 §46.3).
  `PlayerView` gains each player's handicap and drawn bonus (the in-play scenario information).
  Design note `docs/epics/E10-design.md` §40, §46, §49. Nothing to do now.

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
- **E29** (refined 2026-11-30,
  `docs/epics/E29-hd-mod.md`): the HD mod's content, after E27, split with the map-client lane by
  screen at its M1 checkpoint; M1 T1 (the survey) first.

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
