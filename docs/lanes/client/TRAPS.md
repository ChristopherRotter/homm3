# Client lane — standing traps

Moved out of the lane's HANDOFF on 2026-10-24 so that session start stays short; verbatim, grouped by area. Read the group for the area your task touches; delete a trap when it stops applying, merge duplicates, add a new one under its area (a trap of every lane goes into `docs/HANDOFF.md` or the topic doc it belongs to, a `shared/` change).

- **CI may be out** (billing, since 2026-10-12): `clients/scripts/check.sh` stands in, its result in the pull request.
- **CI's Clients job counts as the baseline** (2026-12-04): it records `clients verified (ubuntu-24.04)` on the
  commit it checked, and `scripts/verify-once.sh clients` accepts it, so the setup's baseline runs only the light
  gates on such code (nothing to kill before Wine runs). Before a pull request `clients/scripts/check.sh
  --no-coverage` with the originals staged is enough (the tests CI cannot run); `cargo llvm-cov -p <crate>
  --all-targets --summary-only` only for a pure crate whose coverage is in question.
- **A hosted battle without the original's files** (2026-12-28): `battle::tests::synthetic` (over `lods::synthetic`)
  runs one in its window on tiny made assets, on CI too; a `staged` test skips there and passes, which proves nothing.
- **No freeze for loading content** (the user, at E24 M5's closure, 2026-12-05): the window's loop never stops to
  load or decode (a battle, its sounds, a screen, a clip) while the screen should move or answer. Such work is
  done ahead of time or off the loop, and measured (the window's report: the frames after their time).
- **`BattleStarted` may name a hero the player's view does not hold yet** (at a jump's exit; the reveal comes after
  the command's events; CLT-Q199 (a)): take names and portraits from the battle's own snapshot, never look the ids up
  on the map at the battle's start.
- **A scroll bar takes its profile** (`Scrollbar::new(look, bugs)`; CLT-Q198 (c)): after a caller's `set_value` the
  original's tells no one of a drag back to the value before, the client's always tells the next move. A caller passes
  its own `Bugs`, never a constant outside the comparisons.
- **Tests over the staged installation** (M6 T7b; review item 62, kept so by the user at T7c): `battle::tests::staged`'s `cargo test`s need `Data/H3bitmap.lod` (`$H3_INSTALL`, else `original-data/install`); without it they print "skipped" and pass, so CI checks nothing there. After touching the window's loop, run `check.sh` with the data staged. With `H3bitmap.lod` but not the rest they fail ("H3sprite.lod: not found"): `scripts/sandbox-setup.sh` copies only the engine's files, so `cp -rn` the staged `original-data/.` into the clone right after `sandbox-setup.sh` returns: its baseline runs in the background and reaches these tests minutes later (E27 M2 T6b1: copied hours later, the baseline failed on them) (HANDOFF, "Stage").
- A new dependency of a pure crate goes into `h3-view/tests/purity.rs`'s allowlist deliberately; a window or audio crate belongs in an adapter crate, not in `h3-view`'s pure library.
- Sound in a sandbox: `SDL_AUDIO_DRIVER=disk` (the mix in `./sdlaudio.raw`).
- `winit`, `cpal`, `hound` (and Bevy, eframe, `rodio`) are Apache-2.0-only (`deny.toml`, ADR-0009): the window is SDL 3 (`h3-sdl`; building it: CMake, a C compiler, `clients.yml`'s apt list). Windows: `x86_64-pc-windows-gnu`, `mingw-w64`, the user's `clients/out/win/`.
- `clients/Cargo.lock` is a common path: the verify's `clients-lock` gate (#202) fails when an engine crate's dependencies change it; fix: `cargo update --workspace --manifest-path clients/Cargo.toml`.
- `ci.yml` ignores `clients/**`; `clients.yml` watches `clients/` and the engine crates the client builds (`check.sh`'s "ci paths" keeps that list complete).
- Never run the original from the installation (it writes into its folder): captures run the copy under `original-data/wine/`, the Wine prefix in a directory the shell's user owns; captures never enter git (ADR-0009).
- The original's memory holds the frame drawn, the screen the one shown (design §7.1, §7.9): never render memory's poses as the screen (a cast's first frame: `before`). More in the runbook's "Traps".
- A text table's record numbers are those of the file the game reads first, H3bitmap.lod's (the client's `lods::BITMAPS` order): `original-data/extracted/H3ab_bmp/` holds older copies (ARRAYTXT's records after 82 one lower: E17 M6 T2a2b2); count records with a quoted-field reader, a record may span lines.
- A key family of `clients/text/keys.toml` resolves in the battle viewer only over the entries
  `h3-view`'s `text::entries` lists (an `optional` family it does not list is skipped silently,
  its keys shown as themselves: `artifact` until E17 M6 T5a); check a new key with
  `h3-view text <key>` against the original's tables.
- A key of the client's own pack (`clients/text/en.json`, the keys with no original form) is listed
  by name in `h3-battle-client`'s `text::tests::the_client_s_own_pack_gives_its_keys`: add each new
  one there in its sorted place, or `check.sh`'s test step fails (E27 M5 T1b).
- The wire's stack `morale` and `luck` already hold the timed effects (the engine's materialised, clamped values; its doc said "before" until the server lane's fix): never add Mirth's to Misfortune's again (T2a1 did).
- No float arithmetic or platform transcendental in the client's drawing and timing, the binary included (`clippy.toml`): f32 behaviour in fixed point (`anim::f32_round`), tangents by series; SDL's floats only at the adapter's edge (coordinates, `audio::gain`).
- The harness's `actions` are the viewer's mouse (`pointer::inputs`, design §9.10): a new action
  kind needs both; `hex_point` and `PARK` mirror `h3drive.py`'s; a `key:` right after a `cast:`
  acts at the cast's end in both (T7b-1). `key-down:`/`key-up:` (E17 M7 T1c) are the stills'
  only (`spellbook::still`; `pointer::answering` refuses them; while one holds a button, another
  hotkey's `key:` or a `click:` on an enabled panel button is an error, M7 T4); a still with
  `sound` shows the options dialog's effects' bars at the run's volume 5, which the viewer's
  stills draw at 0. A failed or killed capture lets go of the keys and buttons it held
  (`h3drive.Game.stop`, and `start` before the game; `capture/test_h3drive.py`, which needs numpy
  and runs outside `check.sh`).
- A press's command is `h3_view::mouse::click`'s, by the cursor's kind (E17 M5 T2a): a new kind
  or a changed one needs its press there too; `h3-view`'s `clicks` test checks the presses
  against the engine's legal lists over every scenario's turns (CLT-Q25's walk the one gap).
  Input made while the battle does not take it is dropped at the next turn's start, not taken
  then (design §9.11; the tracker had it queued until T2a).
- Tell spells by `SpellLook::original`, not engine handles (Poison 70). After a hero's cast a
  stack acts by `key:` only (runbook). A sequence's engine command names the handle, the pack's
  order (Stone Gaze 69, Bloodlust 43, Clone 64; E17 M5 T5b1).
- A stack's palette effect spares the palette's entries 0 to 9 (`h3_render::recolour::FIRST`):
  a test DEF needs an index of 10 or more to show it (E17 M5 T5b1).
- Sequences are spectators' records; the engine rolls its own (a box ` n…` or the log ` log`
  listed; a seed searched to match: runbook, "Forced rolls"). Records: army, then war machines.
- A new list of the timeline that `scene::Moment::at` reads needs its reader in
  `anim::Playhead` too (E17 M5 T1a; the frames are drawn through it): the tests check the two at
  every change of every replay (`anim/tests/playhead.rs`), `h3-view sequences` at every recorded
  sequence's.
- The timeline grows a command at a time (E17 M5 T1b, `anim::Growing`): `Player` may read back
  only what the command under way drew (its lists are handed over after each), and a later
  command adds only from the last one's end (the drawbridge's open span the one exception), or
  the playhead and `play`'s frames stop matching; the tests grow every replay and check it.
- A battle fought as it is played (`play`, the window: `live.rs`) has no events when its stage
  is read: a stage lookup that depends on the record's events (`motion::magic`, `motion::casts`)
  needs its `every` branch. A frame at or past a playing timeline's end is drawn only after the
  next command (`Battle::grow`).
- A battle a human plays in the window (`--human`, E17 M5 T2b) grows from every side's events
  (`Live`, `Growing::push_seen`), not the spectator's: an event one side alone sees (a hidden
  obstacle's placement or removal, a Faerie Dragon's `SpellDrawn`) reaches `anim`'s player there;
  an object's sight is `Object::owner` with `Timeline::screen`. While it waits for a human the
  timeline shown is `Growing::waiting`'s copy, so a command starts a fresh playhead
  (`Battle::command`); presses and the battle's keys count only while it waits, at or past the
  timeline's end (`Battle::takes`).
- The mouse's state is followed on from the last turn start (E17 M5 T8a, R3-1:
  `pointer::Follower` caches each turn's observation, legal commands and facing;
  `track::follow_on` resumes from a `Mark`): every growth of the timeline goes through
  `Battle::follow`, and every change of `turned` in place (a re-served turn, the book's aim)
  calls `Follower::touch`, or the cached turns go stale; `pointer::shown` (the whole re-follow)
  stays the tests' reference. A new list of `Shown` dedupes its changes by a field of the
  handler, never by the list's last entry (a resumed follow starts with an empty `shown`: E17 M6
  T4c), and counts in `Lens`.
- A change of the mouse's fidgets (a stack entered, or the battle grown with some entered) carries
  the playhead (`Playhead::carry`, E17 M5 T8b2): it compares the keys shown by now and re-sweeps
  only the keys; every other list goes through `extend`'s checks. A new way to change the shown
  timeline in place goes through one of the two, or `Playhead::new` and a seek.
- The spell book (E17 M5 T3a) is a modal dialog: the battle behind it stands still, so the
  window's `next_frame` returns at once while it is open (scanning the idle steps for a change
  never ends: the window hung). Its hero comes from the side to act's own observation
  (`Live::own_view`): the turn's observation (`Battle::turned`) is the spectator's, without
  `own_hero`. Casts are not in the engine's legal list: ask `h3_battle::cast_targets`
  (`Live::casts_untargeted`). A situation's `actions` run at the frozen clock: after a `move:` the
  original's cursor stays where it was until the clock steps (compare from 100 ms).
- A spell's aim (E17 M5 T3b) is a modal loop of its own: while `Battle::aiming` the window
  takes only moves, a press (the cast at the hex the last move's cursor took, `Shown::aimed`),
  Escape and the right button (`Key::RightButton`), the viewer's own keys still; the battle
  idles behind it. The book takes the mouse's moves as `Input::Book` to `Aim`, `Act` or `Cancel`
  (the battle takes none meanwhile), so a sequence's `cast:`/`aim:` start with `Book`. The aims'
  targets are the engine's, computed where the battle is (`scenario::Turned::of`, `Live`): a
  turn's `aims` hold only the spells asked (the window adds the book's choice as it closes).
  A press reads `Shown::aimed`, which `Battle::mouse` sets: anything that acts on `Shown` in the
  middle of a pass calls `Battle::mouse` first (a move and a press come in one batch: T8b2,
  R4b-1). `Aim::targets` stay sorted and without repeats (`target` searches them).
- Auto Combat (E17 M5 T4c1) is the inputs' (`Input::Auto`, `Input::Stop`; `h3_view::auto`): the
  battle reads them before it decides a turn, so they go through `Battle::switch_auto` and
  `stop_auto` (which update its own inputs at once), never straight into the window's list. The
  turn after a command is decided as it starts (`Battle::play_next`), not when the command before
  it is taken: a stop pressed during that command's action makes a human's turn wait, its outline
  put back (`Growing::outline_waiting`). While it is on, every key but the window's own and every
  press is a stop first (the window's event loop), but on a human's turn waiting that it does not
  play (`Battle::auto_on`, E17 M6 T4b1: its stack's box off, the press that turn's). `Auto::of`
  takes each turn's `itself` (by the boxes): pass `Battle::itself` (its `boxes` history) or
  `pointer::captured` (the comparisons'), never the settings now for past turns.
  Since T8b2 (R5c) the switches and stops carry their turn's index and live in
  `Battle::switches`, never in the window's inputs (Restart and seeks keep them); `h3_sdl` sends
  `Key::Other` for a key without a name (no key table binds it).
  Since E17 M6 T5b1 a command may leave the turn under way going on (the computer's cast for a
  human's hero, `live::Played::turned` false): `Battle::take` then asks Auto Combat of that turn
  (`Auto::plays` to its end), never of a turn to come; and every command the computer gives is
  logged by what asked for it (`live::Ask`), or the unattended check's re-fight (`refight`)
  draws otherwise. Since T5b2b (CLT-Q61) a stop may be read at that cast's end, so every Auto
  Combat over the battle's own turns takes the turns' casts (`Auto::casting`, `auto::casts`:
  `pointer::auto`, `Follower`, `Battle::auto_turn`; `Auto::of` is the tests'), and the mouse
  hands the turn over there (`track::Start::hands_over`, set by `pointer::hand_over`).
- `clicks`' test fights every `situations/*.toml` but `counts`, `sequences`, `set` and
  `to-record` as a scenario: a new file there that is not one joins that list (E17 M6 T5b1).
- A message box (E17 M5 T4a) is modal as the book: while `Battle::message_open` the window's
  `next_frame` returns at once (else it hangs scanning idle steps), every key but the viewer's
  own goes to the box (Escape is Cancel's, never the window's quit) and the mouse's moves reach
  neither the book behind it nor the battle; the battle stands as it was when the box (or the
  book under it) opened. In a still the harness's park move after a `click:` that opened a box
  goes to the box: the book keeps its hint (`msg-mana`).
  An unattended run's presser times a box by the window's clock (`win.ticks_ns`), never the
  battle's, which a notice's box holds (T8b2, R5a-1); a box that gives way to another keeps
  `message_open()` true: compare its buttons (`box_shown`).
- A DEF button the mouse holds runs its own loop (E17 M7 T2, design §13.1): over the battle
  `window::mouse_holds` drops every key but the viewer's own and the right press, keeps the moves
  from the battle and makes it stand once the shown time is at its timeline's end (`next_frame`'s
  `holding`: a record and a Restart's replay play on, M7 T4); a box or dialog opening over it
  ends the hold without its click (`Hosted::before`); a new key, popup or input to the battle
  checks it first. Only an enabled panel button is held (`Battle::enabled`). In a dialog
  `message::Open::holds_mouse` says the same (no description, no hint, the stats dialog's
  creature held in `Open::holds`).
- The result window (E17 M5 T4b1) is a message box (`Asked::Result`): modal, its OK (Enter,
  Escape) ends the window's run, unattended runs leave it open (the presser skips it). Behind it
  the battle stands at its end with the heroes' flags of the moment before (`result::behind`):
  frozen 1 ms earlier, the end's last action is lost. Since T4b2b the harness's `VIDEO.VID` is
  the user's `battle-videos.vid` (`setup.sh`; an empty one without it: no clip), so the original
  plays the window's clip.
  `Battle::end_tune` and the result window's opening run every loop pass: what they read from
  the record's end is computed once and kept (`Battle::survivors`, `Battle::end_seen`; T8b2).
  Eagle Eye's boxes after it (E17 M6 T5c) are `Asked::EagleEye`, not `result_open()`: what
  stands behind both goes by `Battle::darkened`. A sequence's `key:Return`, `key:Escape` or
  `click:` from the battle's end on closes the window, then each box (`Interface::closes`),
  giving the battle nothing.
- The result window's clip (E17 M5 T4b2b, design §7.21): `BINKW32.DLL` reads `timeGetTime`
  through its own import, which `xdd.dll` redirects too (the ack's eighth field 1): an `xdd.dll`
  without it runs the clip in real time under the frozen clock. The DLL counts every decode, a
  redraw's too: two before the first tick put the original's clip two frames late (CLT-Q31,
  `Bugs::Original` only). `Draw::Video` carries the time since the window opened, so the draw
  list changes every millisecond: the window draws the clip at its decodes (`Battle::clip_times`),
  never by comparing lists. Its pixels are the DLL's since E17 M6 T6c1 (`h3-bink`'s DCT is the
  DLL's x87 one, CLT-Q30; the captures' clip frames exact since T6c2); the colours are exact. The clips come from the video archives entry by entry (`videos.rs`; an installation
  copy without `VIDEO.VID` takes `original-data/battle-videos.vid`), never from the LODs. A
  new kind of asset in the batch needs its line in `battle.rs`'s `held`, or the window decodes
  it again at every frame (the clip did: 119 ms late a frame). Since M5 T8b1 the window decodes
  the pair when the battle's end is known (`load_clips`), not inside `clip_times`; a clip it
  cannot decode leaves the slot bare (design §7.21). Since T8b1 the harness fails a run whose
  ack's clip field is not 1 or whose `VIDEO.VID` is empty at a result window (R7-2).
- The tactics phase (E17 M5 T4c2a, design §7.23): its shade is the viewers' (`Moment::shade`,
  which the timeline leaves empty): a viewer that draws a human's turn in the phase sets it from
  that turn's observation (`h3_view::tactics::shade`; the stills the opening's, the window the
  waiting turn's). Its message opens before the first turn: behind it the battle is
  `Moment::before_first_turn` (no outline, the flags one idle step back) and the panel
  `Panels::before` (as built, the defender's colours); the panel in the phase is the layout's
  `[tactics_panel]` (`BattleLayout::panel_in`), which has no log's item: the status line and the
  log's text go nowhere. Played (E17 M5 T4c2b, §7.24): the panel shown is the phase's until
  `EndTactics`, so the window finds a button through `Battle::panel_at`, never
  `layout().panel`; its Space and Enter are `keys::Context::Tactics`, asked before the battle's
  (the table refuses one chord twice in a context); a record's shade over time is
  `tactics::shade_at` (the log's `Action` and `Turn` entries, the turns' battles from
  `Panels::turns`); a placement's walk comes hex by hex in the engine's events (a recording
  sink), and `EndTactics` draws no frame.
- The sounds' waits (E17 M5 T5b2, design §8.3): the timeline waits only with `Stage::lengths`
  (the window once its sound opened, a sequence with `sound`); a new wait site keeps the cue its
  `cue()` returns and calls `Player::wait_for` where the original's `wait_for_sample` stands (a
  stack's own sound by its handle: `wait_last`). The window makes its battle again once the sound
  opened (`Ground::play_sounds`): state set on the first `Battle` before that is lost. A `sound`
  capture counts only the main thread's clock reads and settles the adventure map's sounds first
  (runbook, "Sound"); a sequence without `sound` must stay silent (its timeline would change).
  A creature's sounds keyed by stack id also take the stacks the battle creates, by creature
  (`audio::Voices`, `sound::Lengths::creatures`, `Cue::creature`; T8b2, R6-1), or their sounds and
  waits are lost and a reused id plays the old stack's.
- The panel's and the screen's side is each turn's controller (`Timeline::controllers`, E17 M5
  T5b2): a new list of turns built beside `turns` needs its controller pushed with it.
- A seat on a server (E17 M5 T6b1, design §11.2): the battle idles `Waiting` on both seats'
  turns, so a press counts only while `Battle::takes` (the server's turn served, its queries
  answered), the presser too; the window polls the connection every pass (`Battle::poll`), its
  input wait capped at 10 ms. The clients' clippy bans `std::time::Instant`: an adapter's timing
  takes the window's clock (`win.ticks_ns()`) or a channel's timeout. A local `h3-server` stops at
  the first SIGTERM, its players told and its journals kept, and drains at SIGINT (Ctrl-C; E22 M1
  T2); kill it by its pid (`pidof`), never `pgrep -f`.
  Started on another data directory it makes a new key, which the windows' pins refuse: copy
  `server.key` along (its journals restore its games at the next start: a restart's test).
- A seat over both humans' sides (`GameSeat::both`, E24 M5 T6c, the map-client lane's
  `cross-lane` change; design §5.35 there): it relies on the session's order, the acceptance
  first, each player's events with its snapshot, then the turns; a host that reorders them, or a
  new message between them, breaks the other human's record (`receive_other`). `ToHost::Command`
  and `Query` name their `side`, `Auto` and `Answer` a host's seat's Auto Combat (T6d): a host
  matching on `ToHost` takes every arm.
- A record that opens mid-battle (E17 M5 T6b2, design §11.3): the snapshot's dead lie among the
  corpses (`anim::lies`), so a stage's looks take their creatures; whether a stack lives is its
  timeline pose's (`scene::living`), never the snapshot's `alive`; the records count every
  snapshot stack, a dead or gone one's too. A battle on a server opens again from a record
  opened afresh (`Battle::afresh`): state kept across it in the window resets there.
- A record's `Events` are not all commands' (protocol v38, design §12.25): the battle's start is
  its first `Events` (a seat's from its first message, a spectator's only when it watched the
  start), which the snapshot already shows. Read the commands through `record::commands`,
  `record::commands_from` (a growing record), `Record::commands` or `Record::events`, never by
  filtering `ServerMessage::Events` yourself (81 of 91 sequences paired their commands one off
  so). The start's rule is `record::opens`, by its first event's kind (*provisional*): an event
  the engine or server puts before the first activation, or a command opening with one of the
  three, breaks it silently (only `scenario.rs`' test over its five scenarios would see it). The
  local fight's loop in `battle.rs` reads `played.messages` and `played.events` itself: safe
  only because `Live`'s spectator gets the start inside `hosted`, in the initial record.
- Accounts on a local `h3-server` (E17 M5 T7, design §11.4): an account is a server's (another
  data directory: `--register` again); `anonymous = false` makes every join need `--login`; a
  created game's id is its journal's name in `<data>/games/`; a `battle.toml` game outlasts a
  150 s `--check` at speed 0, `seq-raise.toml` at `--speed 2` reaches the result window in ~25 s.
  `h3-view account` reads the password from standard input: pipe it in unattended.
- `h3_formats`' `c_string` takes printable ASCII alone: an executable string with line breaks
  (the book's place formats) is read by the client's `text::exe_string`.
- The viewer reads `clients/layouts/*.toml` at run time: a layout change made while a batch
  runs breaks (or changes) the release binary's comparisons of the batch (M4 T3b-1: an unknown
  field); keep the layout with the binary it was built for until the batch ends.
- A stack the mouse rests on pauses its animation in the original about 500 ms in, by the
  original's own draws and the same in every run (E17 M6 T5a: `wall-hover`'s Goblins at 500 and
  700 ms, `wall-edges`' stacks alike); the timeline check compares the hovered stack and the
  viewer draws no such pause, so a sequence whose mouse rests on a stack that long fails its
  check: act before it (`wall-hover` acts from 0 to 400 ms), as T4c timed `shade-area` around
  the marks' stalls.
- A capture times out at the main menu when the CPU is busy: run it alone. A fresh sandbox's
  first capture once differed (T7c-2): recapture. A background job stops at 2 h: batches.
  A stopped run leaves the game running (and `pkill -f wine` kills the calling shell too): kill
  the leftovers by process id before the next run, or it crawls. It also leaves an entry's
  registry options written (`army_info`, `grid`, `cursor_shadow`, `movement_shadow`), which the
  next run then puts back as found: unset them (`h3drive.set_setting_dword(name, None)`) first. A `turn:` that never comes
  steps 30 000 ms at about 20 a second (25 minutes): probe the turn order with `at:<ms>` first.
- Sieges: machines acting on their own at the opening act in the battle's start, the record's
  first `Events` (protocol v38; before it they acted before the record opened), which is no
  command and is not drawn (CLT-Q69; CLT-Q20: the defender commands its turrets); the turrets'
  counts need `structures = 1`; in hot seat the original shows the side to act's view (runbook,
  "A siege"). The wire's `Siege::parts` are by wall-shot target (8: the upper tower 0, the lower
  tower 6, the keep 7), not by the original's 18 parts: `siege::TARGET_PARTS` maps them (E17 M6
  T2b2). The opening's turn is not in the timeline's `turns` (its start is the battle's start's,
  no command): before the first, the opening's active
  stack acts (`Battle::box_player`, `Panels::new`). A siege opens on the turrets' turn, then the
  Catapult's, never a creature's: `key:t` finds no creature, and in the Catapult's turn a press on
  a stack opens nothing; a defender stack's dialog needs a Citadel, the keep commanded, hot seat
  and `click:` on the stack (E17 M6 T3c3, design §12.11).
- The Bink decoder (`h3-bink`) is checked against the game's `BINKW32.DLL` since E17 M6 T6c1
  (`clients/scripts/bink-check.sh`, `bink-dll.py`: `binkprobe frames` in YUY2 under Wine, read
  with `h3-view video --original`; design §7.27). The DLL's DCT rounds on the x87 stack, so the
  probe sets the game's control word 0x27F (mingw starts at 0x37F); `x87` emulates it, never
  hardware floats in the crate's sources (its hardware check is `tests/x87.rs`, as the purity
  test forbids relaxing `float_arithmetic` under `src`). A synthetic clip for the DLL ends with
  8 spare bytes (it never reads a file's last 8: `build::TAIL`) and keeps its vectors inside the
  plane (the DLL reads memory outside it); a residue from 128 is CLT-Q68's (`Reading`). FFmpeg's
  old check (E17 M5 T4b2a) needed each frame released before the next and 256-pixel rows. The
  DLL's planes are what `BinkCopyToBuffer` copied (E27 M2 T2b, design §9): only the cells its
  decoding marked changed, the chroma's marks misfiled (CLT-Q122), into the probe's one buffer, so
  the comparisons' frames go through `h3_bink::Target` (`Reading::Original`); a decoder change
  that looks right against the DLL only on the battle's clips may still be wrong on cells whose
  luma stands still (the samples' still cells, `build::still_cells`, check them).
- The Smacker decoder (`h3-smacker`) is checked against the game's `SMACKW32.DLL` since E27 M2 T1
  (`clients/scripts/smacker-check.sh`, `smacker-dll.py`: `smackprobe frames` with the buffer
  types 0 and C0000000; design §7). The DLL reads `SMK2` only, and a synthetic clip for it keeps
  every byte tree and marks no frame a key frame in its size: on either the DLL faults or decodes
  other pixels (design §7.3; FFmpeg's handling stays the unit tests'). Its 16-bit copy keeps a
  skipped block's colours after a palette change (CLT-Q119: `check::original_16` is the
  comparisons' copy, never the shell's). Its rectangles (`h3_smacker::Rects`, E27 M2 T5a2) are
  the DLL's state machine field by field, kept from frame to frame (the decoder's map in
  `Frame::spans` too): a change shows only in the `.rects` lines of `smacker-check.sh`, so run it
  after one; `smackprobe`'s text output needs binary mode (`"wb"`: Wine's `"w"` writes CRLF).
- The clips' sound (E27 M2 T2, design §8): the probes need the stand-in Miles (`mss/MSS32.DLL`,
  `setup.sh`), which runs the DLLs' timers only when pumped. `SMACKW32.DLL` hands Miles whole
  words and flushes a track's tail only after a frame without its packet, so a synthetic Smacker
  clip's last frame carries no sound and its packets whole words (`build::sample`); the ring frame
  plays its sound too. Bink's sound is checked through the DLL's decoder (`binkprobe sound`),
  never its playback (which drops what overflows its ring). `h3_bink::fft`'s transforms are
  generated from the DLL's reading: keep their order of operations and every `.single()` (each a
  store of the DLL's); a change shows only in the samples, so run `bink-check.sh` after one. A
  sample's hash change in `h3-smacker` or `h3-bink` needs the samples checked again against the
  DLL (and FFmpeg for Smacker) before the hashes are updated.
- The start's clips (E27 M2 T5a, design §10): a comparison's Bink decoder needs
  `Reading::Original` (`h3_bink::Decoder::reading`; the default is `Fixed`: two of NWCLogo's
  pixels differ from its frame 19 on), and its frames go onto the back buffer as the DLL copies
  them (`h3_bink::copies`), not through a `Target` of zeros (YUV 0 is green in 5-6-5, the game's
  buffer black or the rim). The screen is not the back buffer: `video_show` shows only the union
  of the DLLs' rectangles (`h3_bink::rects`, `shown_union`), `NWCLogo` is stretched from the
  corner, and the fade copies the back buffer. A `start-*` run takes 20 to 25 minutes; `drawn`
  over the group about a minute (`H3INTRO`'s 2 426 frames decoded in order).
- The clips' sound (E27 M2 T5b1, design §11): with a track and the sound on, `SMACKW32.DLL` times
  a Smacker clip's frames by its DirectSound buffer's cursor, not by `SmackWait`'s clock (frame 0
  at once, 66.66 ms a frame after), so a change to the start's timing needs both paths
  (`SmackSound`, `smack_wait`); a harness run with `sound = true` plays such a clip on `xdd.dll`'s
  stand-in device since T5b2 (the runbook's "The clips' sound on the game's run"). `SmackSound` holds
  only while the buffer never runs dry (every clip of the game): a synthetic clip with a small
  track takes the DLL's underrun path, so its `wait` lines are not compared (`video.rs`'s
  `wait_text`). The game's sound volume is DirectSound's table, not Miles' (T2's formula was the
  stand-in's path). `xdd.dll` and the stand-in Miles (E27 M2 T5b2): `vsound.h`'s 64-bit
  divisions pull in libgcc's helpers, which a DLL links shared (`libgcc_s_dw2-1.dll`, not in the
  run directory: the game then never starts, no ack, an empty `wine.log`), so `setup.sh` links
  `xdd.dll` with `-static-libgcc` (`objdump -p` lists only KERNEL32 and msvcrt). The stand-in
  Miles' buffers are always free, and `BINKW32.DLL`'s service loads while Miles gives a buffer
  (0x10005270), so a probe giving Bink a sound system needs `MssHold` (a loaded buffer stays
  full) or `BinkDoFrame` never returns. Probes under Wine beside a running capture: a prefix of
  their own (`WINEPREFIX`), as the capture's `wineserver -k` ends every process of its prefix.
- Coverage counts regions: an `if let Some(x) = s.get_mut(i) { … }` without `else` leaves one
  uncovered when the index is always inside (route such writes through one helper whose outside
  case a test takes, `h3_bink`'s `dsp::set`), and a `const fn` evaluated only at compile time is
  uncovered until a test calls it at run time. `--show-missing-lines` lists lines only: a `?`
  no test takes any more (E27 M4 T2: a stub's test whose screen got built) shows only in the
  Regions column, so compare the missed regions with the known ones (`book.rs`'s 4); `--json
  --output-path` and its segments of count 0 name the column.

- **The shell's captures** (E27 M1 T2; `clients/capture/h3shell.py`, the runbook's "The shell's
  screens"): the clock is frozen from the game's first read, so a step given while the game is
  still loading, or before it took an input, moves every later time by a step: never wait with
  `h3drive`'s 20 reads alone (`Run.busy_wait`: the game's reads and the clips', still growing
  20 ms later); an input that starts a load takes a `settle`. The game draws its cursor at the
  pointer only on a later tick (every input steps the clock). A clip shows at most one frame a
  step: step long waits in increments (`step:<ms>:<by>`). `xdd.dll`'s ack has 15 fields (E27 M2 T5b2): a stale
  one in any instance's run directory fails every run (rerun `setup.sh`, or copy the new
  `xdd.dll` into each instance). A shot and a clip of one recipe never share a name (their kept
  lines collide). The sandbox's VM restarts end every run and agent: `--record` keeps each recipe
  as it ends; check `uptime` before trusting a wait. An agent's report dies with it (twice, M1 T2
  and T3): brief a sub-agent to write its results to a file as it goes (a run's log, a findings
  file), so a restart loses only the step in progress. A reviewer of many shots reads them as
  contact sheets (six a sheet at half scale, the changed box marked) with full-size crops on
  demand, not shot by shot (M1 T3: 383 shots in 76 sheets). **The game's disk check** (E27 M2 T7): the main
  menu's first pass reads the drive's free space in 32 bits, signed (`main_menu_proc`, 0x50C7A0),
  and below 5 MB shows GENRLTXT 708 and quits; with the free bytes between 2 GiB and 4 GiB + 5 MB
  modulo 4 GiB every run fails at `until:main_menu` (the display: "Insufficient Disk Space"). A
  ballast file moves it: `fallocate -l 3G ballast` took 21.47 GB free (read as −1.2 MB) to
  about 1 GB; free space changes with every build, so check `df -B1 /` before a long run. A recipe's
  second run checks again after its first run's frames (E27 M4 T6's runner: the free bytes
  modulo 4 GiB sized to 1.5 GiB before each recipe, room for builds and frames either way).
- **Wine and `TMPDIR`** (E27 M3 T3b2): Wine 9's 32-bit loader crashes at its start where `TMPDIR`
  is set (the sandbox sets `TMPDIR=/tmp`, found 2026-11-18: wineboot's segfault in i386 libc, or
  `free(): invalid pointer`; `dmesg` shows `segfault at ff…00000`). `setup.sh` unsets it and
  `h3drive.env()` drops it; a Wine command run by hand takes `env -u TMPDIR`.
- **Wine's time zone, a held key, a made save** (E27 M4 T4a): Wine's local time is `TZ`'s, and a
  sandbox session's `TZ` is the user's (Europe/Berlin on 2026-11-20; the system's UTC), so a shot
  showing a save's date changed with the session until `h3shell.py` pinned every run (`tz`, UTC
  by default; a zone without daylight saving time: the original converts by the present offset).
  Xvfb starts with its auto-repeat on (660 ms, then 25 a second): a key held across steps in real
  time repeats, so each shell run turns it off and `key-hold` on for its hold; a second `xdotool
  keydown` of a held key gives no X event. The original's saves differ run to run in three bytes
  (heap pointers after the file's name): never compare a save's digest; a made save's name has no
  space (the kept lines split on it).
- **The shell's viewer side** (E27 M2 T4): `h3shell.py drawn` runs the release `h3-client`
  (`h3-view` until the shell's own crate; rebuild it after a change, or it compares the old one); a recipe's `mask` steps are Python's,
  left out of the viewer's steps (its `stop <k>` counts the viewer's). The window under Xvfb:
  SDL's default renderer (EGL over Mesa) dumps black with `xwd`; `SDL_RENDER_DRIVER=software`
  shows it (the hardware cursor is never in the dump). A by-hand run needs no Wine:
  `apt-get install -y xdotool x11-apps` gives `xdotool` and `xwd` (ImageMagick's `import -window
  root` is in the image; `xset` is not); play inside the shell's window takes a click as a real
  press only as `mousemove --window`, then a plain `mousedown 1`/`mouseup 1` (E27, "Begin calls
  play"; the map-client lane's `h3play.py`). With no window manager the window takes
  `xdotool`'s keys only once a click focused it (`xdotool windowfocus --sync <id>` focuses it
  without a click: the start's clips then take a key). `h3_sdl::Key` names a fixed set of keys: a
  hotkey whose key has no variant there reaches the replay but never the window (E27 M2 T6b1: the
  main menu's N and L), so a new screen's hotkeys are checked in the window too; any other key
  reaches it as `Key::Other` (it skips the start, E27 M3 T1a); in play a typed character no
  `Key` names stops the replay while a hosted dialog types (E27 M5 T7, B1): a recipe types only
  A, C to F, H, K to W, Z (any case), 1, 2 and space into Save's edit. **The scenario screen's
  background** is drawn at random (E27 M3 T1a): under the harness the original's draws are fixed
  by its frozen clock, and the viewer takes them from a recipe's `backgrounds` (0 at an opening
  past them), so a recipe whose original opening shows `gamselb1.pcx` lists it. **A recipe's
  maps** (E27 M3 T1b1): `drawn` gives a recipe's `maps` to the viewer (`--maps`); without it the
  viewer lists every shipped map, the original only the recipe's. **A recipe's saves** (E27 M4
  T4b1): `drawn` makes the client's saves of `made_games` with the release `h3-client save` (its
  maker's `viewer` table) into the run's own `--games` folder at each run, so an engine change of
  the rules or a hash version moves nothing kept, but a maker without `viewer` stops the recipe. **A maker's draws** (E27 M4 T5a): a choice left Random in a maker (a town, a hero, a bonus, a computer's hero) is the original's draw, which no client's save repeats: choose every one by the arrows (every colour human in a hot seat), or mask the drawn cells (`adv-load-more`). The list's rows lie at y 135 + 25 *k*. **The scenario screen's
  redraws** (E27 M3 T1b1, CLT-Q138): each command of the screen is a whole redraw or the select's
  partial one (`Scenario::whole`, `partial`); a new command that leaves it as it was draws the
  original's profile with the last one's stale pixels (design §19.4): say which in the same
  change. **Ties in `scn-sort`** (decision 12): 8 shots stay not exact by design; compare their
  key columns row by row, not their digests. **Into play** (E27 M5 T1c1): the replay runs the map
client's own play in `h3_sdl::Window::headless`, so a map-client merge can move the in-play shots
(`drawn --group options,scenario,advanced,end` after one); its clock moves only in a wait, and a
wait whose timeout is 0 has a frame due (presented after the wait): the steps run at the next. The in-play masks (E27 M5 T1c2) cover the engine's draws and every animated object (the
original's phases are its draws at the map's load): a new in-play shot is measured against the
original's frames and a clip of the map's animation on both sides before its masks are recorded;
a mask hides a dialog drawn over it too (`unmask` before the dialog's shots). Play fades a
single game's map in from the black (E27 M5 T2a): `until:adventure` matches at the fade's end, as
the original's; play's objects' redraws run from there, the original's from the first box's close
(passed over, `MCL-STUB-8`; masked as the objects). A begun game's map at `until:adventure` (a `load` clip's last frame too)
shows the map's first box in the original (its day-1 timed event; after a hot seat's cover's OK
too), which play passes over (`MCL-STUB-8`): look at the original's frame before taking a
difference for draws (E27 M5 T5b: T5a took a box for draws; decision 107). A viewer's `clip` of a fixed length begun before
the black keeps no frame past the black's: begin an in-play clip at the black or later (`step` to
it); a `clip-until` for play's screen crosses it (E27 M5 T5a: the shell's frames to the black,
play's from it, play's first frame always kept and checked for the screen, `Start::going_on`). Play's
end fade (E27 M5 T3b) fades the window's last frame (`h3_sdl::Window::shown`): a frame play shows
after a hosted dialog must go up whole (`texture.held = None`), or a partial upload leaves the
dialog under the map's changed patches (the dialog's frames went past play's texture). A recipe on the adventure map parks
the pointer at (700, 300), the runbook's point (E27 M5 T4a): at (790, 300) play's edge zone (16
pixels) scrolls the view, where the original's under the harness never does, so every later map
shot differs whole. **The map under a hosted dialog stands still** (E27 M5 T7, decision 116,
CLT-Q184: the original's dialogs run the tick alone; play's timeline `under_dialog`): no objects'
step, idle redraw, edge scroll or expiry until the close (the objects only with `[graphics]
animated_map_under_dialogs`). The object masks hid play's animating there for all of M5: a mask
over what should stand still is checked by comparing the client's own consecutive shots under the
dialog outside it (0 pixels), not against the original. **Save in play writes** (E27 M5 T4b): the replay's into its `--games` (`drawn`'s
run folder), where its next opening lists it again; a replay by hand without `--games` writes into
the working directory's `games`, a window without it into the player's folder's (E22 M4), or into the
working directory's when a save of the client's is already in it; since E27 M5 T7 (B6) the replay's load
mode lists the run's `--games` again after each play (with the recipe's times) and its Delete
removes the file from the run's folder. The load mode's kept save is a visit's
(its prototype keeps `NEWGAME`: the making's select does not count), and Save in play starts from
it. A recipe that opens the scenario screen again in play gives each opening's background draw
(`scn-save`: `[0, 0, 1]`), else every later opening differs whole at the screen's edges. **The end
facts** (E27 M5 T6a): an end recipe's pokes stop the replay unless an `over:lost:<x>,<y>` step
follows its last box's OK (the OK's middle in the original's box shot: the probes' `ok` corner +
(33, 16)); play's steps from the first poke to it are passed over, so their shots are not drawn
(the boxes are the map client's), and the map play fades differs by the engine's draws and the
hint bar: split the clip at the lost screen's first frame (`clip:fade:110:10`, masked, `unmask`).
A victory's facts (E27 M5 T6b) are `over:won:<x>,<y>:<days>,<base>,<total>,<difficulty>`: the
values the original's score screen shows, the point where its cursor shows over the fade; split
its clip at the score screen's open (`clip:fade:100:10` from the OK's + 100); a hot seat's fade
differs further by the engine's draws of its Random town and hero (`end-score-press`'s wider
masks). A hot seat's first box is passed over only after exactly its cover's input (decision 111):
another input before it stops the replay there.
**The lost screen's sleep on the harness** (E27 M5 T6a): its 1.5 s of `Sleep` let the harness take
the game for idle and move the clock a step while Wine has not drawn the end fade's black: at
10 ms steps the black and the clip's first wait come at 1 010, not 1 000 (every run); at 5 ms
steps at 1 005 in three runs of four, 1 000 in one. Keep the lost recipes at 10 ms. **A keyboard layout
  under Xvfb** (E27 M2 T7b): this sandbox's Xvfb ignores every keymap change at run time
  (`setxkbmap`, `xmodmap`, `xkbcomp` all exit 0 and change nothing); start it with the layout
  as its default instead: copy `/usr/share/X11/xkb`, replace the copy's `symbols/us` by a file
  whose default `xkb_symbols "basic"` includes `de(basic)`, and pass `-xkbdir <copy>`. Then
  `xdotool key <keycode>` types by the key's place (29 `z`, 34 `ü`, 21 the dead acute); SDL's
  text events compose dead keys with `LANG=C.UTF-8`.
- **A disabled item's look** (E27 M4 T5b1): the original's redraw darkens a shown and disabled
  item after drawing it (its vtable +0x20, the base's `dialog_item_darken` 0x5FE800: a scroll
  bar's, any item that keeps the base's), while a DEF button draws its disabled frame and a
  caption its colour 2 more; `h3_ui`'s `State::disabled` gives only the last two, so a disabled
  bar or picture takes a `Draw::Darken` of its own (the load's duration bar, design §42.1). A
  control the original leaves "not enabled" (bit 2 cleared: a single player's handicap, a load's)
  is drawn up, not disabled.
- **A verdict's count is unmasked; two arrows alike** (E27 M5 T2b1): `drawn`'s "not the
  original's: N pixels in [box]" counts every pixel that differs from the original's run frame,
  masked or not, so a masked in-play shot reads thousands of pixels when only its cursor is off:
  compare the two frames with the shot's masks (`h3shell.shot_masks`) before reading a count. A
  cursor off in a few low bits of its colours is another DEF over the same shape: `crdeflt.def`
  and `cradvntr.def` frame 0 are near alike; draw each DEF's frame at the point and see which
  matches. And a `thiscall`'s arguments are pushed right to left: `push 1; push 0; call
  mouse_set_cursor` is `(0, 1)` (design §4.1 read it (0, 0): CLT-Q182).
- **No kept sound recipe in play; a mask's far edges excluded** (E27 M5 T2b2): a recipe with
  `sound = true` that enters play logs the map's loops beside the dialog's presses, and the
  viewer's play writes no `sample` lines, so `drawn` could never match it: observe with
  `h3shell.py play <id>` (the recipe added for the run, then taken out). A `mask:` box excludes
  its x1 and y1 (`digest`): to the screen's edge is 800 or 600, not 799 or 599.
- **A flag a path tests, read in one function** (E27 M3 T1b2): grep every write of it before
  building or capturing the path (`scripts/exe.py grep '\+ 0x1864\]'`): design §3.3's first
  showing with GENRLTXT 503 was a network game's alone, the constructor setting the flag (a
  harness hold built for it was never reached).
- **The scenario screen draws the game's map, not the list's** (E27 M3 T2b): `scenario_info_draw`,
  the flags and the teams' dialog read the game (`scenario_to_game` loads the selected map), and
  `scenario_select` past the list does nothing, so a command that empties the list leaves the last
  map's players drawn (design §21.2; the client keeps it in `Scenario::game`). The opening also
  rebuilds the list and resets the difficulty from the record (§21.1): check what an opening
  resets before carrying a choice across `Scenario::opened`.
- **A select is not a show** (E27 M3 T2c): `scenario_select` calls `scenario_to_game` whatever
  the change (the description back at its first line, its bar at 0; the kept map taken), the
  sort calls it once more before its own whole redraw, and a difficulty's press or the list's
  showing call neither. In `h3_view::shell::scenario` a select goes through `select` (the kept map,
  `give_to_game`, `show`), a redraw of the panel through `show` alone; a new path that changes the
  selection must pick the right one, and check what the partial redraw leaves (`Description::drew`
  only at a whole redraw or the bar's own draws). The kept map outlives the screen: `Menus::front`
  takes it from the screen that closes.
- **The scenario list imports every map** (E27 M3 T3b1): `maps::entries` takes the game's rules
  (`maps::rules`: the repository's `packs/` beside `clients/`, base, ab, sod) and imports each map
  for the engine's hero offers (`Entry::heroes`); an engine change to the import, the packs' heroes
  or `GameSetup::offer` changes the advanced options' rows, so run `h3shell.py drawn --group
  advanced` after merging such a `master`. A map that does not import offers no hero (no error).
- **Coverage with the original data staged restarts the sandbox's VM** (E27 M2 T5b2 and T6a: the
  setup's baseline and `check.sh`, three runs, one build job or two; every step before coverage
  passed; E27 M3 T1a: a watcher that kills `verify-once.sh`'s tree at `== coverage` leaves
  `cargo-llvm-cov` and its `cargo test` running, reparented: kill them by pid, `ps -eo
  pid,args | grep llvm-cov`, and delete `clients/target/llvm-cov-target`): run the coverage as CI does, `H3_INSTALL` an empty folder (the staged-data tests
  skip; peak memory about 2 GB of 8), with `source scripts/llvm-tools.sh && llvm_tools_env` and
  `check.sh`'s `cargo llvm-cov` line, and the staged-data tests on their own without coverage
  (`RUST_TEST_THREADS=1 cargo test -p h3-battle-client`). CI's green run on `master` stands in for
  a lost baseline. CI's line fails under 100% of the **regions** too (E27 M4 T5b1: an `if let`'s
  untaken else with every line covered): run it with `--fail-under-regions 100`, as
  `--show-missing-lines` lists lines alone.
- **Captures beside builds: memory and disk** (E27 M2 T8): the VM restarted with the Wine runs
  beside a parallel `cargo test` and rustc (7 GB of RAM), so beside captures every cargo command
  runs as `CARGO_BUILD_JOBS=1 RUST_TEST_THREADS=1 nice`, and coverage only with no capture
  running. The disk (about 43 GB usable) filled once: a worktree sharing the clone's
  `CARGO_TARGET_DIR` keeps its own copy of every workspace crate (the debug target 14 GB), a
  coverage target adds about 6 GB, and `start-bink`'s runs write its clip's frames twice;
  `h3shell.py drawn` over every group writes about 10 GB of frames (E27 M3 T1a: the disk filled
  under a coverage build), so run it by groups and delete `clients/out/shell-drawn` after each; the
`start` group alone passed 9 GB (E27 M3 T6, the disk nearly full with the targets and a ballast):
run its recipes one at a time (`--only`), deleting between them. Delete
  `llvm-cov-target` after a coverage run and a recipe's `clients/out/shell/<id>` once it played as
  kept, and size the disk check's ballast (above) before each recipe of a long run. Under that
  load `start-bink`'s 3DO logo (1 ms steps) once showed a frame 1 ms late in one of its two runs
  (5578 against 5577, the same picture; the other as kept): play the start's recipes with
  nothing else running.
- **A run a step off** (E27 M3 T7, the closure's replay): with nothing else running, a recipe
  through a load or a looping clip can play one of its two runs a step off with the same pixels
  (`adv-hotseat-begin`'s load clip 10 ms longer, `end-conquest`'s score clip a frame longer,
  `end-v4-lost`'s shot 10 ms late); each was as kept in both runs played again alone. Play such a
  recipe again before calling it changed. A closure's full replay: about 4 hours on one instance
  (`start-bink` and `start-bink-sound` 53 and 55 minutes each); a runner that writes each recipe's
  line as it ends resumes after a VM restart. After a VM restart (E27 M5 T7) the harness's own Xvfb
  had no other client, reset whenever `wineserver -k` ended the last game, and five recipes failed
  at their first `xdotool` ("Can't open display: (null)"): `h3drive.py` and `h3shell.py` start it with
  `-noreset` since; an Xvfb started before that change keeps resetting (end it, or hold a client
  on it: `DISPLAY=:99 xprop -root -spy &`, `x11-utils`).
- **Sandbox routines as a skill:** GitHub (pull requests and CI by REST), waiting for long jobs, worktrees for concurrent fixers, VM restarts: the skill `homm3-sandbox-session`.
- **A replay test's stack** (E27 M5 T6a): a debug `Replay` is 45 KB and each temporary takes its own
  slot, so a test function holding many (`begin_shows_the_full_bar_fading_then_play_s_notice_stops_the_replay`:
  1.3 MB) nears the test thread's 2 MiB stack; new assertions over a played replay go into a test
  of their own (a helper returning the replay keeps its frame apart: `at_play`), never appended.
- **The sound tests** (E17 M7 T4): the battle client's tests open SDL's dummy audio driver
  (`h3_sdl::Audio::open_driver`) through `audio::tests::dummy`, which holds one lock for the
  test: a new sound test takes it, or two devices race. `window::tests::NO_FRAMES` (a test's
  thread-local) makes `frame_at` fail, for a start that fails after the sound was lent.
- **A worktree's linked data** (E17 M7 T3b2): `drawn` and the staged-data tests read the
  repository's own `original-data/` and `clients/target/release/`, so a worktree links both to
  the main clone's; `.gitignore`'s `original-data/` matches a directory, not a link, so
  `git add -A` commits the link (add `original-data` to `.git/info/exclude` first). Sharing the
  main clone's `clients/target` keeps SDL's build; drop its `incremental/` folders when the disk
  runs short (about 8 GB after a baseline).
- **A client started by a test or a harness sets `H3_PLAYER_DIR`** (E22 M4; `check.sh`, `h3drive.py` and
  `h3play.py` do), else it reads and makes `~/.local/share/hommage`. A new file of the player's goes
  through `h3_battle_client::folder` (`file`, `own`), one of the program's through `assets`, the
  installation through `install`: never a path relative to the working directory. A trial of the package
  also sets `H3_INSTALL` to an empty folder: Windows names the profile's folder itself, `APPDATA` does not
  move it.
- **Every write of the three programs goes through `h3_battle_client::writes`** (E22 M4's reviews), which
  refuses a path in an installation; clippy bans any other (`clients/clippy.toml`), and a program started
  needs an `#[expect(clippy::disallowed_methods)]` with its reason. A rule changed in the root `clippy.toml`
  goes into that file too (`check.sh`, "clippy policy"). On the way to a place: `Path::join("")` leaves a
  slash at the end, and `read_link` on `link/` follows the link instead of reading it.
- **Neither `check.sh` nor the client's CI job compiles the clients' Windows code** (the release's build does,
  without clippy): after a change to it, from `clients/`, `cargo clippy --all-targets --target
  x86_64-pc-windows-gnu -p h3-sdl -p h3-battle-client -p h3-map-client -p h3-client -- -D warnings` (mingw-w64).
- **Release builds of the client** (E22 M4): Windows' needs `g++-mingw-w64-x86-64` beside gcc's (SDL has C++
  files); 8 to 18 minutes at two jobs. A Linux one outside the container (`build-client.sh --container`)
  asks for the build machine's glibc. An SDL update fails `packaging/notices.py --check` until its entry in
  `packaging/notices.toml` is reviewed (the entry says how).
- **The links under Wine and GLib**: Wine 9's shell does not look in `HKCU\Software\Classes`, so `start
  hommage://…` finds nothing there, which says nothing about Windows. GLib does not start a desktop entry whose
  program path holds a `%`; `register-link` refuses such a path on Windows. Wine 9 crashes ("free(): invalid
  pointer") with `TMP`, `TEMP` or `TMPDIR` set, and needs a UTF-8 locale for a path outside ASCII.
- **The sandbox's disk after a full capture** (E17 M6 T7a): about 43 GB usable; the 91
  sequences' `clients/out/frames` (9 GB) and `out/drawn` (3.6 GB) beside the client's targets
  left none for `check.sh`'s coverage build ("No space left on device"). Delete them once the
  counts are recorded. Never edit `clients/capture/*.py` while a capture batch runs: each new
  `frames --only` process imports the file as it then is.
