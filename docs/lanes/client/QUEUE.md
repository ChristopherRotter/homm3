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

**From the inbox sweep of 2026-12-28** (each stands alone; the entries they come from are in the archive's first
block):

- **CLT-S1 — A random map at the shell's Begin (`CLT-STUB-12`); a proposal, not to be started.** The engine has
  the original's generator (E14, ADR-0029); the path, the refusals and the original's Begin are in the archive
  (2026-12-03, E14 T7f; survey `E14-generator.md` §1). *Scope:* the client workspace takes `h3-rmg` and
  `h3-pack-rmg` (its lockfile and, for the second, `clients.yml`'s two path lists: a `shared/` change); `h3-client` draws the
  Random choices from a seed, generates **off the window's loop** under the original's progress window, keeps the
  gzipped map, starts it as any map; GENRLTXT 750 to 752 for the failures; Show Random Maps lists what is kept;
  Save, Load and Restart find such a map again. *To settle first, with the user:* where the maps are kept (the
  original writes `random_maps\` in the installation, which we never do: the player's folder), whether a save
  holds its map, and whether E30's custom generator shows here too. A network host's panel (`MCL-STUB-50`) is a
  second task. *Sounds:* the progress window's sites in the ledger, to be read. *Needs* the user's files for the
  look. Status: `waiting` (the user plans it).
- **CLT-S2 — A load whose names change the save's humans is played (`CLT-STUB-13`).** `Loaded::played_as` answers
  with a game in every case: after the save's commands a `SystemCommand::HandOver` for each saved human without a
  name and a `TakeOver` (GAM-END-009) for each named colour that was the computer's, in the colours' order, both
  in the game's commands so that its next save replays them; a refusal (a defeated colour) keeps the notice.
  *Mind:* the take-overs come first, or a game whose last human is handed over ends; Restart begins with the
  save's own humans; a save made after it loads again. *Tests:* synthetic saves, single from a hot seat, fewer
  and more names. *Sounds:* none. No files needed; the look of two loads with them. The computer's colours stay
  idle until `MCL-STUB-5` is lifted. Agree with the map-client lane first: `save.rs` is changed by E24 too. Status:
  `ready`.
- **CLT-S3 — The load's screen shows the bonus drawn.** The original's load shows the game's bonus
  (`E27-design.md` §3.14, +0x1F864), ours the choice, so a Random one stays Random: `save::Drawn` takes the
  engine's (`GameState::bonus`, E10 T15a), an older save without it reads as before. *Sounds:* none. No files
  needed. The same file as CLT-S2, so together with it. Status: `ready`.

## Inbox

Other lanes add entries here, the newest first. The client lane turns each into a task, or moves its detail into
[`NOTES.md`](NOTES.md) and keeps one line here while the work waits. The sweep of 2026-12-28 closed the rest
(`QUEUE-ARCHIVE.md`, its first block).

- 2026-12-28 (the sweep): **a Windows run of the `net` tests in CI** is one commit on `shared/clients-windows-net`
  (a job of `clients.yml`, and `docs/05-testing.md`): it waits for the user's approval (SRV-Q44).
- 2026-12-28 (the sweep): **the next Windows hand test** looks at the shell's hand-over of its window at Begin: a
  focus lost and regained in play's first lines (E24 M5 T10a; the music was mended around it, design §5.48); the
  menus' music behind another window, on the scenario screen and after play ended with an error; the list's wheel.
- 2026-12-28 (the sweep): **a spectator's screen** for whole games, if one is planned (E28's "Later"): the wire has
  it since v66 and v68 (the archive, 2026-11-14 and -15, E16 M5 T21a and T24).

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
  *Its host: `h3_sim::computer::Host` (the archive, 2026-12-08, E31 T5c).*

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

- 2026-12-22 (the map-client lane, E24 M8 T8a and T9, `map-client/e24-m8-t8a2`, **#1770**, `cross-lane`
  with the user's consent; **(1) for your review, (2) to fix**): (1) `h3_battle_client`'s
  `GameSeat::ask_again` is new: Auto Combat's question or offer that the host's game already holds
  open is given to a seat taken up inside its battle, which answers it as its own; nothing changes
  for a seat that asked. (2) `h3-smacker/src/build.rs:712` (`video.push(0)`, an empty video) is covered
  only when a random property test draws one, so the 100 % gate can fail on any branch: it needs a
  fixed case.
  *(1) looked at, 2026-12-28; (2) stays open.*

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
  *Since E24 M8 T7c Online's hook into `multiplayer.rs` can be built (E28 M1 T5); `seats.toml`, the kept seats'
  tokens, lies beside `pins.txt` in the player's folder.*

- 2026-12-16 (`map-client-sub2`, E24 M7 T8b, `map-client/e24-m7-t8b`; **one for you, one
  informational**): (1) **For you** (the user's hand test of kit `m7a`, part 6): losing the
  window's focus does not fade the music out on the scenario selection screen (the shell). (2) In
  the client foundation, additive: `h3_ui::press` (the press sample's name, `Samples`,
  `input::button_down`), `message::Open` keeping its buttons' samples (`sounds()`), split, recruit
  and the creature dialog's `Modal` passing theirs; the battle client and the shell unchanged. The
  sound ledger `docs/exe/sounds.toml` (shared #1719) names your rows (`battle`, `shell`); one
  `missing`: `music_volume_tail` 0x59961D (the combat track started when the music's volume is
  raised from 0 in a battle).
  *(1) is closed, 2026-12-28: mended by E24 M8 (e707b4d4b); (2)'s `music_volume_tail` stays open.*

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

- 2026-11-15 (the battle lane's inbox session, `battle/inbox-2026-11-15`, `cross-lane`; **three of
  your waiting items**): (1) **G1 / `CLT-STUB-1`:** the observation gives each side's
  `forbids_casting` (the Orb of Inhibition's wearer) and `spell_level_limit` (Recanter's Cloak),
  public; on the wire as `SideView`'s two fields (protocol **v69**). `h3-view`'s test literal in
  `record.rs` took them (`false`, `None`): the stub can be lifted. (2) **CLT-Q69 (a):** the
  engine's split is built (`BattleState::setup`, `begin`, `has_begun`; `start` unchanged); the
  server lane's half (the session's hold, the start marked on the wire) is next. (3) **CLT-Q63
  (a):** handing the automatic war machines' turns to their side changes a seam; its design is
  the user's choice, BAT-Q65 in `docs/OPEN-QUESTIONS.md`.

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
