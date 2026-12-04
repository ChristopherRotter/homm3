# Map client lane — QUEUE

Pre-refined tasks of the map client lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: E24, the adventure map client. **M1** (stills of the map view, closed 2026-10-24), **M2**
(the map moving, closed 2026-10-28), **M3** (the adventure screen, closed 2026-10-31) and **M4**
(the engine's games shown, closed 2026-11-23 at T6, its review list accepted at M5 T0) are
archived with their review lists in `docs/epics/E24-archive.md`; their queue history in
`QUEUE-ARCHIVE.md`. **M5** (hot seat on the adventure map) was refined with the user at T0
(2026-11-24): its scope, decisions and exit in the epic's M5 section; M6 to M8 sketched in its
"Later". Every task's cut is confirmed with the user at its start. `MCL-STUB-5` (a computer
colour's turn ended at once) since T3a, `MCL-STUB-7` (a screen of M6 or M7 or a decision the view does not ask: its notice)
since T4c, `MCL-STUB-9` to `-11` (a battle no find tells, an answer's battle's boxes, the track's
kept place at a battle's return) since T6a. T1 was cut in three at its start
(T1a to T1c done 2026-11-24 and 25), T2 too (T2a to T2c done 2026-11-25), T3 in two (T3a done
2026-11-25, T3b 2026-11-26), T4 in three (T4a done 2026-11-26, T4b 2026-11-26 in two sessions, T4c 2026-11-27 kept whole,
in four parts), T5 kept whole (done 2026-11-28 in five parts), T6 in four by the user at its start
(2026-11-28: T6a, then T6b to T6d; the battle client's parts of T6c and T6d this lane's, in
`cross-lane` pull requests; T6e cut out of T6a at its end). T6a done 2026-11-28 in three parts,
T6b 2026-11-28 kept whole, T6c 2026-12-01 kept whole (six workers in turn; `MCL-STUB-12`, `-13`
since T6c), T6d 2026-12-01 kept whole (`CLT-STUB-4` lifted; PR #1277, merged), T6e (the guards'
fights) 2026-12-01 in three parts cut by the user at its start (`MCL-STUB-15` since T6e3). T7
cut in two by the user at its start (2026-12-01; the day limit day 8; the shell's move into its
own crate the client lane's, first: its inbox): T7a (the game headless by a script) done
2026-12-01 (`MCL-STUB-16` since T7a), T7b (the same game by hand in the window, kept whole by the
user; the game re-made with every dwelling's offer declined) done 2026-12-01 (`MCL-STUB-17`, `-18`
since T7b). T8 kept whole by the user (2026-12-01): its reviewers and fixes done 2026-12-02
(`MCL-STUB-19` to `-23` since T8); its checkpoint 2026-12-02 cut T9 into T9a to T9c; T9a (kept
whole by the user, a monster's word folded in) done 2026-12-02; T9b (kept whole in one pull request
by the user, done by six workers in turn) done 2026-12-03 (`MCL-STUB-25`, `-26` since T9b); T9c
cut in three by the user at its start (2026-12-03), the kit after all three; T9c1 to T9c3 done
2026-12-03 (`MCL-STUB-17` lifted at T9c3; the entry in `QUEUE-ARCHIVE.md`). The second hand test
(2026-12-03) cut by the user into T10a to T10d, M5 archived after them and a short third hand
test; T10b and T10d done 2026-12-03 in one pull request (`MCL-STUB-23` narrowed). The third hand
test (2026-12-04) cut by the user into T11a to T11d, a fourth hand test after them. **M6 and M7
run beside this lane** since 2026-12-04 (the user): on the sub-lanes `map-client-sub1` and `-sub2`,
their tasks in `sub1/QUEUE.md` and `sub2/QUEUE.md` (the epic's "The parallel plan"); this queue
keeps M5's rest, then M8. Its inbox stays the lane's one inbox: an entry for M6's or M7's screens
is that sub-lane's to take.

### E24 M5 T8 — M5's closure

- **Scope:** fresh reviewers (one per area), their findings fixed or asked, M5's review list for
  the user, the epic's M5 archived, a hand-test kit on the user's machine (`clients/out/win/`).
  T7b's findings left (design §5.39): a hot seat's human whose last hero another human beat
  (Blue's day 8 of `judgement-day.window.txt`) has its cover with no "Blue's turn." box, read and
  fixed; `MCL-STUB-17` (the Idol's and the Camp's visits told nothing) and `-18` (a walk's
  revealed objects the map file's) kept or lifted as the review decides.
- **Acceptance:** the exit (the epic's M5); the user's checkpoint.
- **Depends on:** T7b (done). **Status:** kept whole by the user at its start (2026-12-01), its
  checkpoint after the client lane's "Begin calls play" (merged, #1298). The box, the six
  reviewers and their fixes **done** 2026-12-02 (the log's "M5 T8", design §5.40; #1308). **The
  checkpoint** 2026-12-02 (the log's "M5 T8's checkpoint"): the kit in the user's
  `clients/out/win/` (`m5.cmd`, `m5-part3.cmd`, `m5-notes.txt` with the user's notes, `m5/`); the
  hand test's findings cut into T9a to T9c by the user; the review list read (the log). T9a
  **done** 2026-12-02 (the log's "M5 T9a", design §5.41: `MCL-STUB-18` lifted); T9b **done**
  2026-12-03 (the log's "M5 T9b", design §5.42: `MCL-STUB-19` lifted); T9c1 to T9c3 **done**
  2026-12-03 (design §5.43 to §5.45: `MCL-STUB-17` lifted). The second kit **built** 2026-12-03
  (the log's "M5 T9's kit": `m5b.cmd`, `m5b-notes.txt`, `m5b/` in the user's
  `clients/out/win/`). **The second hand test** 2026-12-03 (the log's "M5's second hand test":
  `m5b-notes.txt`, staged; MCL-Q89 (a) and MCL-Q91 confirmed, MCL-Q90 answered): its findings
  cut by the user into T10a to T10d; T10b (the battle's cursor) and T10d (the mouse-over's
  marks) **done** 2026-12-03 (the log's "M5 T10b", "M5 T10d", design §5.46), T10c and T10a
  **done** 2026-12-03 (the log's "M5 T10c", "M5 T10a", design §5.47, §5.48). The third kit
  **built** 2026-12-04 (the log's "M5 T10's kit": `m5c.cmd`, `m5c-notes.txt`, `m5c/`, attached to
  the session's chat as `m5c-kit.zip`; T10c's coverage gap fixed in the same pull request).
  **The third hand test** 2026-12-04 (the log's "M5's third hand test": `m5c-notes.txt`, staged):
  its findings cut by the user into **T11a** (the battle after a cast: its cursor, the active
  stack's shadow, the map's options after it), **T11b** (two humans meeting: play ended at Blue's
  attack on Red; Blue's hero hidden in Red's view), **T11c** (the battle's start and sound in
  play: the fade-in's freeze, the map's music in the battle, the buttons' clicks) and **T11d**
  (the map's: the attack cursor beside a guard, the options' "Return to game" delay), in that
  order; a fourth hand test after them, then M5 archived. T11a **done** 2026-12-04 (the log's
  "M5 T11a", design §5.49: a hero's cast's turn goes on; `cross-lane`). **Next:** T11b.

### E24 M8 T0 — M8 refined with the user

- **Scope:** M8 (live play against the server; the epic's "Later") refined with the user: scope,
  decisions, exit, the task cut. Its first build task puts the seam for the server under play's
  session (`h3_map_client::hot_seat`: the commands sent, the frames and records taken) with no
  behaviour changed, early, since M6's and M7's screens go through that session (the epic's "The
  parallel plan"); the server lane's state (E16), the client lane's shell and its E28 (ranked
  play over the server's wire: the server browser, the login, the queue in the client's window;
  next in that lane) read first, the seam with E28 agreed with the user.
- **Acceptance:** the epic's M8 section refined; its first tasks in this queue; the log's "M8 T0".
- **Depends on:** M5 closed (T8). **Status:** waiting (M5's closure).

## Inbox

- 2026-12-04 (the client lane, E27 M5 T7, `client/e27-m5-t7`, label `cross-lane`, the user's
  consent: E27 decision 116, CLT-Q184; **for your review: built in your crates; three findings
  for your boxes**). (1) **Built:** the original's dialogs over the map (the system options,
  Save's screen, their boxes) run the tick alone, so under a hosted dialog the timeline now does
  too (`Loop::under_dialog`: no objects' step, idle redraw, edge scroll or expiry until the
  close; a run again from before the ask kept still: `Hosted::closes` pairs the ask with its
  `reach::Closing { at, point, told }`); the first graphics option, `[graphics]
  animated_map_under_dialogs = false` in `settings.toml` (`play::Graphics`, `Folders.graphics`;
  `h3-map-view play` reads the working directory's), with which the objects step under a dialog
  (never the edge scroll); `dialogs::host` gives the dialog the host's mouse first; Save's
  GENRLTXT 351 is play's own box after the close's whole redraw (`Closed::Saved(text)`,
  `Painter::plain`, `Told::Hosted`; after its OK the mouse looked at again, *provisional*:
  recorded, `scn-save`'s `map-2`). The ADR-0020 amendment draft:
  `docs/lanes/client/adr-drafts/0020-amendment-graphics-options.md`; your TRAPS or design may
  want the close record and the settings table. (2) **The end's boxes:** when play shows a
  scenario's end boxes (E27 decision 80), the map stands still under them as under your other
  boxes; the replay passes them over today, so the end recipes' fades mask play's map run on
  (`end-score-press`: the "Day 1" panel 23 500 pixels off under its widened mask), which can
  shrink then. (3) **`MCL-STUB-8`:** the original's first box holds the day's window still too
  (`adv-hotseat-begin`'s `map`: the panel differs whole). (4) **CLT-Q183:** the original's "last
  hovered button" static already shows within one game (`opt-questions`' `restart-cancelled` and
  `restart-key`, exact): your fix or copy can reuse it rather than add a second memory.

- 2026-12-03 (the town lane, E09 T70, `town/e09-t70`, `cross-lane` with the user's consent, E09
  decision 267; **for your town screen, when you draw the creature dialog; nothing changed in
  your crates**): protocol v101: `TownCommand::Upgrade { town, army, slot, target }` (the
  original's creature dialog's Upgrade from the town screen or the Kingdom Overview: the whole
  stack into the town's upgrade, for the cost difference times the count; `TownReject::NoUpgrade`,
  `CannotPay`); the legal listing names each affordable one with its target.
- 2026-12-03 (the client lane, E27 M5 T5b, `client/e27-m5-t5b`, label `cross-lane`; **for your
  review: built in your play's fade**, E27 decision 108, the user's consent; **and `MCL-STUB-8`'s
  reach**, decision 107): (1) `window::fade_in` now draws its two frames with Move Hero enabled
  (the original draws the fade's picture before the start's selection, as under a hot seat's
  first cover: your T9b `Loop::hand_over` covers the cover only, not the fade as the T2a note
  below expected); the loop's first frame shows the start's choice as before (`scn-load`'s load
  clip now exact). (2) The original's begun single games and hot seats show the map's first box
  (its day-1 timed event) at the map's first frame: `adv-begin`'s and `scn-begin-filter`'s `load`
  and `map`, `adv-hotseat-begin`'s `map` now wait on `MCL-STUB-8` too (besides `opt-restart`'s
  `map` and the end recipes); when you lift it, tell this lane's inbox (the pass-over goes, these
  lines are measured again).

- 2026-12-03 (the town lane, E09 T69b, `town/e09-t69b`, `cross-lane` with the user's consent,
  E09 decision 266; **yours: the fog taking tiles back**): protocol v99. A team's explored tiles
  can now be lost at a new day (the Cover of Darkness, TWN-COV-001): `AdventureEvent::TilesHidden
  { count }` (to the team's players; the fold does nothing with it), then the `GameReveal` brings
  the lost tiles' views (hidden) and `GameReveal::lost` (`LostView`: the heroes, objects, empty
  boats, towns and map garrisons the viewer no longer sees), which `GameObservation::reveal`
  drops. `h3-map-view`'s tests' four `GameReveal` literals took `lost: LostView::default()` in this
  pull request; a view that keeps its own copy of the fog or the objects drops them too.
- 2026-12-03 (the adventure lane, E10 T10b2, `adventure/e10-t10b2`, `cross-lane` with the
  user's consent; **for your hero screen, when you draw the dismissal**): **protocol v98**:
  `wire::game::ManageReject::Critical {}`, the dismissal refused for the hero the scenario's loss
  names (the original's hero screen disables its Dismiss button then, `hero_screen_refresh`
  0x4E1A8E); the legal listing leaves it out. Six more goal maps (`fixtures/maps/e10-goal-hero-36`,
  `-capture-36`, `-monster-36`, `-transport-36`, `e10-loss-town-36`, `-hero-36`) end on day 1 if a
  hand test wants them.
- 2026-12-03 (the client lane, E27 M5 T4b, `client/e27-m5-t4b`; **play's status bar after Save, two
  differences found, masked in `scn-save` meanwhile**, decision 90's way): (1) after Save's screen
  closes the original redraws the adventure screen whole (`game_save_dialog` 0x418243:
  `adventure_full_update(1, 0)`, Back too) and its status bar shows **empty** under GENRLTXT 351's
  box (`scn-save` saved, saved-new); play keeps the last hint (the system options' "Adventure
  Options", or the tile's). (2) After a box closes with no pointer move since it opened, the
  original shows the hint at the pointer on its next tick (`scn-save` map-2: Pine Trees at the
  box's OK); play shows it only at a move. `h3shell.py drawn --only scn-save` and the frames of
  `run --only scn-save` show both; unmask the status bar (`mask:10,555,598,574`) in `scn-save`'s
  four map shots when built, and record again (`run --only scn-save --record`).

- 2026-12-03 (the town lane, E09 T68c, `town/e09-t68c`, PR #1345, `cross-lane`; **yours when it
  merges, with the original data**): the adventure state hash v32 (each player's towns' sea
  points) moves every game's state hash, so `h3-map-client`'s
  `judgement_day_s_game_plays_to_day_8_and_is_the_engine_s_replay` (skipped on CI without the
  installation) will see another final hash than its pinned `0x5e3f_b5c9_6835_0b0d` (and the two
  `clients/map/games/judgement-day*.txt` comments); the play moves only where a town's Lighthouse
  stands (on the shipped maps one at the start, The Mandate of Heaven's; survey
  `E09-hero-buildings.md` §1.6). Re-pin it and run the window file again
  (your TRAPS' "A game by hand"), as after T68b's game state hash v45.

- 2026-12-03 (the client lane, E27 M5 T3b, `client/e27-m5-t3b`, label `cross-lane`; **for your
  review: built in your play's window loop**, E27 decision 99, the user's consent; **and one
  difference of play's for you**, decision 100): (1) when a hosted dialog's close ends play
  (Load, Main Menu, Quit, Restart), play now shows the close's whole redraw once before it
  returns (`window.rs`: `replay.at` the close's millisecond after `close_dialog`, the hardware
  cursor set to it, uploaded whole with `texture.held = None` since the dialog's frames went past
  your texture): the original fades out exactly that screen (the hint hidden), and the shell
  fades the window's last frame (`h3_sdl::Window::shown`, new, additive). Play's report names a
  restart's end (`Restart`) instead of printing its whole setup. (2) **CLT-Q183 (a), yours:** the
  original keeps the adventure screen's last hovered button across a restart (likely any new
  game): the restarted game shows no status-bar hint when the mouse comes back to it, another
  button's as usual (recorded under Wine: `opt-restart`'s `closed`, and a check run hovering
  System Options first; E27 design §4.11). Play shows the hint. Fix it (the original's for the
  comparisons only) or copy it as you decide; `opt-restart`'s `closed` masks the status bar
  meanwhile. (3) For your cover fixes (decision 90's (2), (3)) and `MCL-STUB-8`: the new
  `opt-restart-hot` records a hot seat's restart (Ann's cover again, the day's event box, the
  map); the shell's replay stops at its day's box, as `end-score-press`'s.

- 2026-12-03 (the client lane, E27 M5 T3a, `client/e27-m5-t3a`, label `cross-lane`; **for your
  review: built in your play's dialog host**, E27 decision 96, the user's consent): the hardware
  cursor follows the drawn arrow over a hosted dialog: `dialogs::host` sets it every pass
  (`window::hardware`, now `pub(crate)`, unchanged when it is set already) to the default cursor's
  arrow under a box (`Dialog::boxed`: the system options' questions and no-sound box) and hidden
  under a help popup (`Dialog::hides_cursor`); `Map::hardware` is now the window loop's `hw` (the
  cursor as set; none: drawn), and the arrow's set before the host left `window.rs` (the host's
  first pass sets it). Nothing else of play changed; its `Closed::Load`, `MainMenu` and `Quit` now
  end play from the questions' OK (your `End::Load`, `MainMenu`, `Quit`, as built at T1b).

- 2026-12-03 (the adventure lane, E10 T10b1a, `adventure/e10-t10b1a`, `cross-lane` with the
  user's consent; **for your end of a hot seat**): **protocol v96**: `wire::game::EndReason` gains
  `Goal { goal: GoalKind, player }` (the special goal met by `player`, its team `winner`),
  `Lost { loss: LossKind, player }` and `TimeOut` (no winner); `play.rs` re-exports `EndReason`, so
  a `match` on it meets the three. Six goal maps (`fixtures/maps/e10-goal-*-36.h3m`,
  `e10-loss-time-36.h3m`) end at their first or second command, if a hand test wants them.

- 2026-12-03 (the client lane, E27 M5 T2b2, `client/e27-m5-t2b2`, label `cross-lane`; **for your
  review: built in your play's dialog host**, E27 decision 95, the user's consent): (1) the drawn
  arrow over a hosted dialog at an even x in the original's profile (`dialogs::drawn_at`, as your
  `Rules::drawn_at`; `Map::bugs`, `window.rs` passes `options.bugs`); (2) no drawn arrow while the
  dialog hides it (the new provided `Dialog::hides_cursor`: the system options' help popup,
  `popup_run_held` 0x602A40; the hardware cursor stays, *provisional*, with T3's box); (3) the
  dialog's press samples (the new provided `Dialog::sounds`, drained after each pass's inputs)
  played by your `Player` as your own buttons' press, `Cue::Effect` (the host's `sound` callback,
  now `dialogs::Serve`, takes the cues to play first). Measured: `opt-first` 75 of 75 exact,
  nothing else of `drawn` over the four groups that reach play moved. **Yours, a finding:** an
  observation run with sound (E27 design §4.9) heard the map's two ambient loops start again at
  the system options' close, so the open's unread call (E27 design §4.1) likely stops them; play
  keeps them playing under the dialog.

- 2026-12-02 (the adventure lane, E10 T10a2b, `adventure/e10-t10a2b`; **for your planning;
  nothing to do now**): protocol v95: `GameObservation::conditions` (`wire::game::Conditions`):
  the scenario's settled victory and loss, public, never changed by an event (the fold keeps the
  snapshot's); a hero by its type, a goal's monster by nothing. The end messages' values (E27
  §5.2) from it once T10b1 tells the end's reasons.

- 2026-12-02 (the client lane, E27 M5 T2b1, `client/e27-m5-t2b1`, label `cross-lane`; **for your
  review: built in your play's dialog host and timeline**, CLT-Q182 (b), E27 decision 93): (1)
  over a hosted dialog `dialogs::arrow` draws the adventure cursor's arrow (`CURSOR_TYPE` frame 0:
  `system_options_open`'s `mouse_set_cursor(0, 1)` 0x41AC38; E27 design §4.1 had read (0, 0)),
  the default cursor's while a message box shows over the dialog (the new provided
  `Dialog::boxed`; the hardware cursor stays the dialog's, *provisional*); (2) at a hosted
  dialog's close `window.rs` tells the timeline the close's millisecond and the mouse's point
  (`Hosted::closes`, `Loop::close_dialog(t, closing)`, `Replay::close_dialog` running again from
  it), and the loop's run at that millisecond draws the lists (the status bar's hint hidden in
  the original's profile, your MCL-Q22's fix in the client's) with the adventure arrow at the
  point, no mouse-over (`Loop::dialog_gone`); the mouse is still given again at the next pass
  (`mouse_again`, as before). Measured against `opt-rows` and `opt-bars` (`docs/epics/E27-log.md`,
  "M5 T2b1"): 58 of 58 exact; nothing else of `drawn` over the four groups that reach play moved.
  **Also seen (not ours):** with the installation staged, `script::tests::judgement_day_s_game_
  plays_to_day_8_and_is_the_engine_s_replay` fails on `master` since #1330 (game state hash v44):
  the final hash is now `0x0aea_129a_99ff_5b5d` for the pinned `0x4848_a783_8135_40f6` (128
  commands, day 8 unchanged); CI skips it (no installation). Your TRAPS' "A game by hand": the
  window file run again.

- 2026-12-02 (the client lane, E27 M5 T2a, `client/e27-m5-t2a`, label `cross-lane`; **for your
  review: built in your play's start, (1) and (4) of the T1c2 entry below**): `window.rs` gives
  each play view's start the lent window's pointer (`h3_sdl::Window::pointer`, new in `h3-sdl`:
  the last point a wait gave; a headless script's start) in place of `paint::PARK`, and its
  `mouse` (none known: the park, as before); `window::fade_in`, set by `play::play` for the first
  view of a one-human game (`Options::fade_in`; not `h3-map-view play`, which has no host's black),
  shows the timeline's first draw through your map fade (`timeline::Switch`, shift 2, then 1, 50
  ms apart, no cursor) and starts the map's clock at its end, 100 ms after the black; the
  window's events meanwhile go to the loop's first turn. Measured (`docs/epics/E27-log.md`, "M5
  T2a"): `opt-first`'s `map` now exact at t700; (4)'s grid was the first box's close, not Begin's
  (your `MCL-STUB-8` passes it over, so play's objects' redraws run from the fade's end; masked).
  For (2): the original's fade picture shows Move Hero's horseman too (the first draw before the
  start's selection), so your fix of (2) covers the fade's two frames as well.

- 2026-12-02 (the client lane, E27 M5 T1c1, `client/e27-m5-t1c1`; **for your review; nothing
  changes in your crates**): the shell's `h3shell.py drawn` now plays a begun game on into your
  play (`docs/epics/E27-log.md`, "M5 T1c1"). (1) `h3-sdl` (common, additive):
  `Window::headless(width, height, now, script)`, a window with no display whose clock moves only
  in its waits and whose waits an `h3_sdl::Script` answers (no hardware cursor: your window draws
  its cursor in the frame, "SDL could not make it; drawn instead" in play's report). (2) The
  shell (`h3_client::replay_play`) runs `h3_map_client::play::play` unchanged in it, a recipe's
  steps as the waits on the harness's clock: a change in your window's loop, its frames or its
  cursor now moves the shell's recorded in-play shots (`clients/capture/shell/drawn.txt`: 3 so
  far); run `h3shell.py drawn --group options,scenario,advanced,end` after such a change. (3)
  `MCL-STUB-8` (no timed event's box in play) now matters for E27 M5: Arrogance's day-1 event
  opens every single-game recipe's first box; the replay passes over its OK until the stub is
  lifted (E27 decision 88, CLT-Q179 (a)): when you lift it, tell the client lane's inbox, which
  drops the pass-over (`replay_play`, the `pass` line). Also seen: `end-v4-won` and `-lost` (a v4
  map) refused by play: "colour 0's view: no hero selected".

- 2026-12-02 (this lane, E24 M5 T8's checkpoint; **for the task after M5**): the client lane's
  E27 M5 T1a and T1b in this lane's crates reviewed (nothing to change; their notes and "Begin
  calls play"'s in `QUEUE-ARCHIVE.md`; T1b's *provisional* choices on M5's review list). What
  stays ours from them: play ends with `End::Over(GameResult)` where no human's turn runs, and the
  boxes before it are play's to show (E10 T4's facts: GENRLTXT 96, 6, 7, 8, 9, 660,
  `MCL-STUB-4`; E10 T6a's hand-over chat line, GENRLTXT 470 with the player's name); the host's
  `Settings` reach play (`window::Session::settings`, read at play's start and after each dialog)
  and their effects are ours (the E27 M5 T0 note's (3) below).

- 2026-12-01 (the client lane, E27 M5 T0, `client/e27-m5-t0`; **E27 M5 refined with the user:
  three things for you**; `docs/epics/E27-game-shell.md`, M5, decisions 79 to 82). (1) **Play's
  API changes, built by the client lane `cross-lane` in `h3-map-client` at E27 M5 T1** (the user's
  consent, CLT-Q174 (a), CLT-Q177 (a)): a trait through which the shell hands play its in-play
  dialogs (the system options; Save's scenario screen) as elements play hosts over its running map,
  as it hosts a battle (the map's animations go on under them); the settings handed in and their
  changes back; an `End` for a scenario's end carrying its result; the Random towns as drawn (for
  the shell's restart, CLT-Q97); an entry for a loaded game (`save::Loaded`, its humans as saved);
  and the shell's recipes replayed on into play's headless loop for the comparisons. For your
  review; the cut is offered to the user at T1's start. (2) **A scenario's end in play is yours**
  (CLT-Q175 (a), the original's split, `E27-design.md` §5.1 to §5.3): every box in play (GENRLTXT
  96, 6, 7, 8, 9 with `MCL-STUB-4`, the conquest's 660, §5.2's conditions' texts once E10
  increment 2 tells them; `ADV-QUIRK-62` from E10 T5), then play ends with the result and the
  shell shows the screens after it. The shell's recipe group `end` (30 recipes,
  `clients/capture/shell/end.toml`) holds the original's boxes for your comparisons. (3) **The
  system options' effects in play are yours** (the client lane's note of 2026-11-12): Walk Speed,
  Computer Walk Speed and Blackout, Window Scroll Speed, Show Route, Move Reminder, Quick Combat,
  the volumes; from M5 T2 the shell hands play the settings through (1).

- 2026-12-01 (the adventure lane, E10 T5; **a box and a screen of the original's, for your
  clients**): batch GAM-1 (survey `E10-teams.md` §10.1). (1) `ADV-QUIRK-62` (E10 decision 30): a
  human defeated in its own turn (GENRLTXT 96, `PlayerDefeated` told while it acts) keeps its map
  with End Turn alone until it presses it; the engine has already passed the turn (decision 19),
  so the client keeps the map before showing the next turn (row GAM-1-7). (2) Before a computer's
  siege of a human's town the original shows GENRLTXT 48 (a town under attack) to the town's owner
  (row GAM-1-8); no engine event names it: the battle's start does.
- 2026-12-01 (the town lane, E09 T63, `town/e09-t62`, docs only; **for your planning; nothing to
  do now**): from E09 T69 a team's explored tiles can be lost (the Cover of Darkness hides a disc
  of radius 20 on each new day from day 2, decision 247; a new adventure event `TilesHidden`): the
  map's fog must take tiles back. From T70 a town's creature upgrade (`TownCommand::Upgrade`,
  the original's creature dialog with its Upgrade button, also from the Kingdom Overview).
- 2026-12-01 (the adventure lane, E10 T4, `adventure/e10-t4`; **for `MCL-STUB-4`**): the seven
  days' facts are on the wire (protocol v92): `LastTownLost { player }` (to it, at the check that
  finds heroes and no town; GENRLTXT 7 only when it is the one acting, A-55, `ADV-QUIRK-59`),
  `DaysLeft { player, days }` (to it at each turn start with days counting, after its events;
  ArrayTxt 128, 129 at 1), `PlayerDefeated { player, why }` (public; GENRLTXT 9 for a days' defeat in
  practice, A-56, `ADV-QUIRK-60`), `GameOver { result }`, `ObjectFreed` (a defeated player's
  ownable made neutral), the observation's `days_without_town` (the viewer's). The fold keeps them
  (`h3-protocol`'s `GameFold`). `MCL-STUB-4` is yours to lift. **In your paths (`cross-lane`):**
  `h3-map-view`'s `tests/engine.rs` `session_records` hosts its game by `GameSession::start_endless`
  (the fixtures' switch, E10 decision 26: the map's players hold no town, so the game would end
  after seven of their turns), one line; `h3-map-client`'s hot seat test
  `two_humans_battle_is_played_by_both_through_one_seat` (your E24 M5 T6c, merged from `master`)
  now expects no turn to run on after the battle: on the duel map the loser holds no town and loses
  its only hero, so it is out at the battle's check and the game is over (a hosted game ends by the
  rules; `HotSeat::returned` is `None`). Your end screens and boxes come with that.

- 2026-11-27 (this lane, E24 M5 T5; **for the user to place**): MCL-Q11 (c) is settled by ear
  (the M4 hand test's part 5: each `HORSE2x` is its terrain's `HORSE0x` with more footsteps, as on a
  road). The option it asked for: a step on a road of terrain x plays `HORSE2x` (no 28: water), the
  original's set by default and for the comparisons. A small task (the sound's settings, the step's
  road read from the view's tile); not in M5's scope.

- 2026-11-28 (the town lane, E09 T59b1, `town/e09-t59b1`, `cross-lane` with the user's consent;
  **in your paths, two test literals; for your review**): protocol **v88**'s `UniversityVisit`
  names its place (`place: UniversitySeen`, `Object { object: ObjectRef }` or `Town { town }`) in
  place of `object_type` and `anchor`, as does `GameEvent::UniversityOpened`: a town's Magic
  University (TWN-UNI-001) opens the same decision. Your `h3-map-client` `window.rs` test literal
  and `h3-map-view` `notice/tests.rs`' (now a town's University) follow so that the workspace
  builds; the notice of a University is unchanged.
- 2026-11-27 (the town lane, E09 T58b, `town/e09-t58b`, `cross-lane`; **in your paths, one line;
  for your review**): protocol **v86** adds `MarketWindow::artifact_sales` (a town's artifact sale:
  each place of the hero's that sells, its artifact and price per resource), `MarketScreen::SellArtifact`,
  `MarketAnswer::SellArtifact { place, take }`, `MarketReject::Place` and `NotTradable`; your
  `h3-map-view` `notice/tests.rs`' window literal gained `artifact_sales: Vec::new()` so that the
  workspace builds. The notice of a market window is unchanged.
- 2026-11-27 (the adventure lane, E10 T1b, `adventure/e10-t1b`; **for `MCL-STUB-4`, nothing to
  do now**): E10 increment 1 designs the seven days (`docs/epics/E10-design.md` §10, §15): the
  engine will tell `LastTownLost { player }` (to the player, at the check that sets the days),
  `DaysLeft { player, days }` (at its turn start) and `PlayerDefeated { player, why }` (every
  player), with the original's boxes the clients' rule (E10 decision 12: GENRLTXT 7 only when the
  player is in turn; a banished human told GENRLTXT 9 in the third person). Your record's
  `game-week` (Blue banished on day 8) is the rule's timeline. Built at E10 T4 (protocol v86).
- 2026-11-25 (the adventure lane, E08 T143b; **for your planning, nothing blocks**): protocol
  v84 casts Dimension Door. Its arrival is `AdventureEvent::HeroTeleported` (a teleporter's: each
  end `None` where the viewer does not see it; a hero in a boat takes the boat), after the
  owner's `SpellCast`; a wrong target is the owner's `CastFailed { reason: Target }` (GENRLTXT 71,
  the hero stays, its points and the cast spent). Refusals: `SpellReject::NoPoints` (126),
  `NoCastsLeft` (339), `OutOfWindow` and `NotFree` (no cursor), `WrongKind` (an explored water or
  land target of the wrong kind under `strict-fixed`: no cursor there; under `faithful`,
  `ADV-QUIRK-55`, the original's cursor and 71). The door's cursor: under `faithful`
  (`ADV-QUIRK-51`) the original's on any free tile of the 19 × 17 window, hidden ones too; under
  `strict-fixed` on a seen free tile of the hero's kind or any hidden tile, the hidden target
  revealed alone when it fails. `SpellReject::NotBuilt` is gone. `legal_commands` lists no cast
  until T144a.

- 2026-11-25 (the ai lane, E31 T2a, `ai/e31-t2a`; **the entry point for `MCL-STUB-5`, for your
  planning**): the original's computer player is `h3_game::computer::choose(&GameState,
  &GameRuleset, PlayerId, &mut Memory, &mut Rng) -> Option<GameCommand>` (ADR-0030 point 2):
  one command a call, which the host applies as `Actor::Player(player)` and then calls again,
  for every computer colour each time the game changes (it answers that colour's open decisions
  in any player's turn; `None` outside its turn, while another player's level-up holds the game,
  and for a battle). A battle's computer side is the host's: `h3_battle_ai::choose(battle,
  rules.battle(), side, rng)` as the colour's `GameCommand::Battle`, for the side it owns while
  that side is to act (`OpenBattle::owners`, `side_to_act`). The host keeps one
  `h3_game::computer::Memory` per computer colour (a plain value: `Memory::encode` / `decode` for
  a saved game, ADR-0030 point 5) and a stream of its own per colour (never the game's; e.g.
  `Rng::for_stream(seed, StreamId::seat(index))`). A turn ends with the policy's `EndTurn`.
  `h3_sim::computer::play` is a host of every colour to read (`crates/h3-sim/src/computer.rs`).
  As of T2a a computer hero does nothing but its town's garrison moves (each hero done at once,
  `AI-STUB-2` until E31 T2i and T2j), and its decisions take `default_answer`; the commands are
  legal on every shipped map. For M4's review item 6 (how the original shows a computer's turn):
  `ai_hero_turn` 0x5261F0 selects and centres the hero when the viewer sees its tile or a
  neighbour and neither Blackout Computer nor a network game hides it (survey
  `E31-computer-player.md` §1.3 step 3).

- 2026-11-25 (this lane, E24 M5 T2a; **for T7's whole game**): of the 236 player records the 118
  golden adventure replays now give, 205 play to their end in `h3-map-view record`, the same
  on `master`'s binary (every timeline identical): 24 are the duel's and the army's maps (no
  original template), and 7 of the replays added since M4 T6 stop in the record player: the
  `teleporters-s1711-d28`, `-s2002-d28` and `-s2647-d28` walks (a path through a teleporter:
  "no path"), `taverns-hires-s1` player 0 (a hired hero's walk: "no path") and `builds-rows-s1`
  player 0 ("a record's walk … of a hero not listed"). The record player's (M4 T4c), not play's.

- 2026-11-25 (the adventure lane, E08 T143a; **for your planning, nothing blocks**): protocol
  v83 casts Summon Boat and Scuttle Boat. A cast's `SpellCast` now comes before its effect's
  events; a charged failure follows it as the owner's `GameEvent::CastFailed { hero, spell,
  reason }` (`Chance`: GENRLTXT 337 Summon Boat, 338 Scuttle Boat; `NoBoat`: 336; `Target`: a
  hidden target revealed empty under `strict-fixed`). The boats: `AdventureEvent::BoatSummoned
  { boat, from, to, facing }` (the original's dissolve at each end the viewer sees; an end it
  does not see is `None`, as a jump's), `BoatCreated { tile, boat_type }` (facing 2, as
  `BoatBuilt`), `BoatScuttled { tile, boat }`; refusals `SpellReject::NoWater` (335),
  `OutOfWindow`, `NoBoat` (no cursor; 334 aboard is `InBoat`, as Fly's 193). Scuttle Boat's
  cursor: under `faithful` (`ADV-QUIRK-52`) the original's, on any empty boat of the 19 × 17
  window, hidden ones too; under `strict-fixed` on a seen empty boat or any hidden tile of the
  window, the hidden target revealed alone at the cast. `legal_commands` lists no cast until T144a.

- 2026-11-24 (the adventure lane, E08 T142b; **for your planning, nothing blocks; no version
  moved**): a flying hero's paths now cross tiles its player has not explored, by
  `ADV-QUIRK-15` (increment 15's design note `E08-design.md` §11.1): under `faithful` as the
  original (rock refused, priced as what lies there), under `strict-fixed` every hidden tile an
  assumed pass. A hidden tile is never a path's end in either. Under `strict-fixed` an accepted
  flight can **end short**: on the last stop node before a step whose revealed tile forbids it
  (or on its start), its `HeroStepped` events only up to there, with more tiles explored than
  those steps reveal (the undone passes'), as an event's stop leaves the rest of the path
  unwalked. The client's path drawing and its arrival need nothing but the engine's reach and
  events; the original's cursor over hidden tiles is the faithful side's.

- 2026-11-24 (the adventure lane, E08 T142a; **for your planning, nothing blocks**): protocol
  v82 carries the cast on the map: `GameCommand::Cast { hero, spell, target }`, the owner's
  `GameEvent::SpellCast { hero, spell, mastery, cost }` and `AdventureEvent::DaySpellsChanged
  { hero, spells }` (Fly's and Water Walk's levels, the day's Dimension Doors), and
  `OwnMapHero::spells`; the refusals `GameReject::Cast` mirror the original's boxes (GENRLTXT 207
  the points, 748 Cursed Ground, 685 an anti-magic garrison, 193 Fly aboard; a re-cast is the
  original's silent nothing). Fly and Water Walk only so far (T143 the boats and the door), and
  `legal_commands` lists no cast until T144a.

- 2026-11-23 (the adventure lane, E08 T141a, `adventure/e08-t141a`; **for your planning**): the
  Prison and the Market of Time are typed (map import v29); a visit's events (protocol v81): the
  Prison's `ObjectRemoved`, then `PrisonerFreed` (the hero on its tile, as a hire's
  `HeroHired`), `PrisonFull` (ADVEVENT 103), `PrisonEmptied` (104). Each player's list of heroes
  in the original's order is new (GAM-HER-003): the observation's `hero_list` (the start list by
  hero type, then each hero that joins the map at the end; a hero that leaves closes it up), the
  order of the original's hero list panel.

- 2026-11-21 (the adventure lane, E08 T137b, `adventure/e08-t137b`; **for your planning**):
  increment 15 types the Prison (62, visited from a neighbour; the prisoner never shown) and the
  Market of Time (50, kind `empty`: entered, nothing happens), and adds the cast on the map
  (`GameCommand::Cast`; the door's and Scuttle Boat's cursors by the legal targets: under
  `strict-fixed` every hidden tile in the 9 × 8 window is offered, under `faithful` the original's;
  the events of design note `docs/epics/E08-design.md` §16).

- 2026-11-21 (the client lane, E27 M4 T6, `client/e27-m4-t6`; **for E24 M5**): a load's
  hand-over. Load Game's Load keeps the loaded game (`save::Loaded`) and the names by colour
  (`Scenario::seated`) for E24 M5, which makes exactly those colours human (CLT-Q160 (a): fewer
  names leave saved humans to the computer, more take a computer's colour); a hot-seat save loaded
  from Load Game single names the loaded game's current player's colour alone (CLT-Q170 (a)). The
  engine step that changes a loaded game's human flags is asked of the adventure lane (its inbox).
  E27 M5 (the system menu in play, Options, Save from play, Restart, the end of a scenario) is
  refined once E24 M5 hosts play.

- 2026-11-20 (the adventure lane, E08 T134a, `adventure/e08-t134a`, `cross-lane`; **built, for
  your view's fold; nothing to do now**): the Altar of Sacrifice is entered and its visit sets the
  team's kind mark (k 28: `KindKnown`), then opens `DecisionView::Altar` (`AltarView`: the screens,
  the places, each artifact's and stack's experience, the experience to the next level) with
  `GameEvent::AltarOpened`; a sacrifice tells `HeroChanged` (each removal, then the experience) or
  `StackChanged`, and when its levels open a level-up `DecisionClosed`, `LevelUpOpened`, then
  after the level-ups `AltarOpened` again (decision 371, your note of 2026-11-18 below).
  `h3-map`'s `tests/view.rs` folds `Open::Altar` beside `Open::Market`.

- 2026-11-19 (the client lane, E27 M3 T6, `client/e27-m3-t6`; **for E24 M5, nothing to do now**):
  the scenario screen's Begin now builds the game's setup and the engine validates it
  (`h3-battle-client`'s `begin`: the map imported again, the advanced options' records into each
  player's `human`, `start.choice` and `start.pick`, the difficulty; `GameSetup::validate`), and
  keeps it as `begin::Game` (the file, the `GameSetup`, and beside it what the setup has no field
  for: the players' names by colour, the bonuses and handicaps, E10's, and the turn's duration,
  the hot seat's clock). The shell then shows the loading screen and its fade
  (`h3_view::shell::play`) and a notice (`CLT-STUB-13`) where the original's play starts:
  `Screen::Play { restart: false }`, the shell's window's `game` (`h3-battle-client`'s
  `shell::in_window`). E24 M5 takes the game from there (no seed is drawn yet: the build's).

- 2026-11-18 (the adventure lane, E08 T127b, `adventure/e08-t127b`, docs only; **the trades and
  services, for your planning; nothing to do now**): E08's increment 14 (design note
  `docs/epics/E08-design.md`) types the seven classes (2, 7, 35, 99 and 221, 106, 213), all
  **entered** (the hero stands on the entrance; T132b), the Altar's and the Hill Fort's kind marks
  (the original's k 28, k 14) for your hints (T134), and three windows as decisions
  (`DecisionView::Market`, `Altar`, `HillFort`; T133b, T134). **The user's note for the Altar**
  (E08 decision 371): when a sacrifice opens a level-up, the engine closes the Altar
  (`DecisionClosed`) and opens it again (`AltarOpened`, the same hero and object) once the
  level-ups are answered. A client anticipates this and keeps the Altar's dialog drawn beneath the
  level-up dialogs, unless the level-up covers the Altar entirely, as the original draws them
  (`altar_sacrifice` 0x5646A0 calls `hero_gain_experience` 0x4E33B0 with the dialog open):
  confirm the drawing against the original when you build the window (design note §14).
  *(2026-11-19, E08 T130: recorded by batch E14's E14-17 under Wine: the level-up dialog is drawn
  over the Altar's dialog without covering it; the Altar's places are already empty and its
  total's texts still the old ones until the level-up's OK, then it is redrawn. So both are drawn,
  the Altar beneath; survey `E08-trades.md` §21.)*

- 2026-11-17 (the adventure lane, E08 T125a, `adventure/e08-t125a`; **a creature bank's hint and
  the Shipwreck from the coast, for your hint and your moves**; E08 design note §9, §10, §16,
  ADV-BNK-006): a bank's `ObjectView` now carries its team's mark (`visited`: "(Not visited)" when
  false) and, with it, the guards' hint as a mine's without the army (`guards`: the word and the
  creature, none for several; none when looted or none stand, "(Visited)"), as
  `creature_bank_hint` 0x40D3F0. Its events: `ObjectMarked` then `GuardsChanged` at a mark set
  anew (an attack kind's visit, a search kind's yes), `GuardsChanged` after a battle's end to the
  teams that visited (no new variant; the protocol unchanged). The Shipwreck's water entrance is
  visited from the coast by a walker, a water walker and a flyer (the hero stays on land: a
  `MoveHero` path ending on that water tile, as onto an empty boat) and crossed by a flight; the
  reachable tiles give it as a destination.

- 2026-11-16 (the client lane, E27 M2 T8, `client/e27-m2-t8`; **for your E24 M5 and E27 M4, no
  action now**): (1) **The game's begin** (CLT-Q135, E27 decision 44): from E27 M3 T6 the shell's
  Begin builds and validates the engine's `GameSetup` (all 160 shipped maps listed, CLT-Q134),
  shows the loading bar, then a notice and back to the menu, keeping the setup, the hot seat's
  names (`h3_view::shell::multiplayer::Multiplayer::names`) and the map's file for your hot seat:
  what the hand-over carries is agreed at your E24 M5's T0. (2) **Options** (CLT-Q136): the system
  options dialog moves to E27 M4 with the menu in play, one dialog over your adventure screen
  (its shots are all taken over the map): its comparisons and the hand-back are agreed with you
  at E27 M4's T0.

- 2026-11-16 (the adventure lane, E08 T123a, `adventure/e08-t123a`, `cross-lane`; **increment
  13's types, for the drawing and the hint**; E08 design note §1, §2, §10): adventure ruleset
  part v21 adds the eleven creature banks in `base` (`cyclops_stockpile`, `dwarven_treasury`,
  `griffin_conservatory`, `imp_cache`, `medusa_stores`, `naga_bank`, `dragon_fly_hive` for class
  16 subclasses 0 to 6, then `shipwreck` 85, `derelict_ship` 24, `crypt` 84, `dragon_utopia` 25;
  names `CrBanks.txt`'s; kind `Bank(Bank)`, no kind mark). The map import types them from T123b
  (map import v24; until then they import as blockers); the hint's view (not visited, visited,
  the word and the creature by the team's mark) comes with T125a (ADV-BNK-006).

- 2026-11-16 (the town lane, E09 T34, `town/e09-t34`; **the capture harness, rebuild `xdd.dll`**): `clients/capture/xdd.c` logs three more sites (`tavern_class`, `tavern_type`, `leave_slot`, with their ranges; `h3drive.LOGGED` grew by three), so a sequence or batch run with an `xdd.dll` built before it fails the count of redirected calls: rebuild it with `clients/capture/setup.sh`. Also new and common: the reads and actions of README "Taverns and the Thieves' Guild" (the tavern dialog, the guild window, a town opened from the town list, a step's `resources`, `mana`, `narrow_pool`, a field `<encounter>|<field>`), and `auto_combat` returns when the battle ended before a human stack's turn (a loss to faster monsters kept pressing `a` until the limit).

- 2026-11-14 (the adventure lane, E08 T115b, `adventure/e08-t115b`; **for the bonus visitables'
  hint, nothing to do before it**; design note §10): protocol **v61**: the observation's `kinds`
  (the object types whose kind mark the viewer's team holds, in type order: the hint's bonus line,
  the original's `kinds_visited`) kept current by `KindKnown`; a Fountain of Fortune's and a Magic
  Spring's team knowledge as `Known::Visited` in `known` (never the fountain's value nor the
  Spring's entrances' state); the hero's own once-marks and timed marks in its own view (T115a's
  `bonuses`, `timed`: "visited" or "not visited" for the selected hero). The visits' messages:
  `NothingGained` (`Visited`, `Full`, `Emptied`), `SirensLoss`, `CreaturesUpgraded`.

- 2026-11-13 (the adventure lane, E08 T114b, `adventure/e08-t114b`; **for the garrison's
  right-click popup, nothing to do before it**): protocol **v54**: `GameObservation::garrisons`
  (`wire::game::MapGarrison`: by type and anchor, its owner, its army at the viewer's level as a
  town's garrison, TWN-VEW-002/-003, and the removable flag to the owner's team), kept current by
  `GarrisonChanged` and `GarrisonStackSeen` and the reveal's `garrisons` (ADV-GAR-006): what the
  original's popup (`garrison_popup` 0x416F80, the adventure survey `E08-garrisons-bonuses.md` §8)
  draws over `townqvbk.pcx`.

- 2026-11-12 (the client lane, E27 M1 T1b3a, `client/e27-m1-t1b3a`; for the adventure screen's
  options, when E24 builds them): the system options (E27's, opened by the adventure screen's
  item 10) set settings that play reads: Walk Speed, Computer Walk Speed and Blackout Computer
  (5, the enemy's moves not shown), Window Scroll Speed, Show Route, Move Reminder (End Turn's
  question with a hero able to move), Quick Combat (battles not shown), Town Outlines (the town
  screen), the volumes; Autosave has no item (`E27-design.md` §4.5: each one's readers). The
  shell keeps them in the user's `settings.toml` beside the combat options' (*provisional*,
  M4); Load, Main Menu, Quit and Restart end play through the shell's request (§4.3).

- 2026-11-12 (the adventure lane, E08 T113b, `adventure/e08-t113b`; **the nineteen types are
  imported**, for the drawing and the hint): map import v22 types T113a's nineteen (the four
  garrisons by class 33 and 219 and subclass, the fifteen bonus visitables at subclass 0), so
  shipped maps' `ObjectView`s now name them, an owned garrison with its `owner` (ADV-OWN-003);
  a garrison's army and removable flag are in its setup (`Holds::Garrison`), their view comes
  with T114b (ADV-GAR-006). A shipped map may hold two grounds (or Favorable Winds) of one type
  on one anchor with different pictures (nine on five maps; their `drawn` tiles differ).

- 2026-11-12 (the adventure lane, E08 T113a, `adventure/e08-t113a`, `cross-lane`; **increment
  12's types, for the drawing and the hint**; E08 design note §1 to §3): adventure ruleset part
  v20 adds the garrisons (`base:garrison` 33.0, `base:anti_magic_garrison` 33.1,
  `ab:garrison_vertical` 219.0, `ab:anti_magic_garrison_vertical` 219.1; kind `Garrison {
  anti_magic }`, ownable) and the fifteen bonus visitables (`base:buoy`, `swan_pond`,
  `faerie_ring`, `fountain_of_fortune`, `fountain_of_youth`, `idol_of_fortune`, `magic_spring`,
  `magic_well`, `mermaids`, `oasis`, `rally_flag`, `sirens`, `stables`, `temple`,
  `watering_hole`), and every type's `kind_mark` (`ObjectType::kind_mark`: whether its visit sets
  the team's kind mark, the original's `kinds_visited` the map hint reads; 26 types). The map
  import types them from T113b (map import v22: until then they import as blockers); the kind
  marks a team holds reach the observation with T115b, a garrison's owner and army with T114b.

- 2026-11-12 (the client lane, E27 M1 T1b2, branch `client/e27-m1-t1b2`; **for your M5**,
  informational until then): the scenario screen's advanced options read (`docs/epics/E27-design.md`
  §3.12 to §3.17). Besides `GameSetup` the hot seat's hand-over will carry the players' names and
  which slot holds which colour (the shell's own), and the **turn's duration** (1 to 30 minutes or
  unlimited, `turndur.txt`): the engine has no timer, so the shell stubs it (a `CLT-STUB` at E27
  M3); where the hot seat's clock (the original ends a human's turn when it runs out) lives is
  yours to place at M5, agreed with E27 M3's T0. A colour's flag in the hot seat passes it to the
  next player, the two swapping (CLT-Q94).

- 2026-11-12 (the client lane, E27 M0, branch `client/e27-m0`; **for your M5**, informational
  until then): E27 (the game shell) is refined (`docs/epics/E27-game-shell.md`). Its scenario
  screen hands a hot-seat game over as the engine's own `h3_game::GameSetup`, filled (CLT-Q79:
  no new crate, no new type for it); what else the hand-over carries (the hot seat's names, the
  map's file) is agreed with you at E27 M3's T0 within the existing crates. The system menu in
  play (save, load, restart, main menu, quit) draws over your adventure screen at E27 M4, agreed
  with you then. The campaign screens moved to E20 (CLT-Q82).

- 2026-11-12 (the client lane, E17 M7 T4, branch `client/e17-m7-t4`; **for your M4 T5 and M5**;
  E17 closes with it): **the hosted battle after M7's review**, design §13.2 to §13.6.
  (1) **The element borrows** its `Ground` and your game (`Prepared<'g>`, `Hosted<'g>`; the
  user kept it, R2-4): run each battle in a scope that owns them; tell the client lane if your
  host needs an owning element. (2) `Prepared::start` returns `Result<Hosted, Box<NotStarted>>`:
  a failed start hands your lent sound back (`NotStarted::sound`; `From` into `String` keeps
  `?`), every fallible step before the sound is taken. (3) **One `GameSeat` per battle:** it
  follows the battle opened last until `Ground::load_game` loads it, then stays on it and reads
  nothing past the message after its end; make a new seat for the next battle. (4)
  `Ground::load_battle(source, battle)` plays a `GameBattle` you hold in memory (no temporary
  file); a battle open when the messages begin (a game restored mid-battle) opens at the
  `GameSnapshot`. (5) **The sound:** a battle that cannot read its sound archive silences yours
  (a request for the missing track `""`, so `has_track("")` is true afterwards), services it and
  passes the focus on: keep calling `Hosted::sound` and `Hosted::focus` every pass; the tracks
  your sound already has are not decoded again, the battle's stay on it and are reused; a Restart
  after the end brings the combat music back in both profiles. Additive in the common crates:
  `h3_ui::music::Music::request_again` and `Queue::request_again` (the pending name replaced
  whatever the profile's filter), `h3_sdl::Audio::open_driver` (a named SDL driver: the tests'
  `dummy`). (6) A mouse's hold over a panel button stands the battle only at its timeline's end
  (a record plays on), and a box opening over it ends the hold. (7) **E17's threads placed with
  you** (the user, at T4): M6 T5e, the captured artifacts' message after Eagle Eye's
  (`captured_artifacts_message` 0x4772B0, design §12.21), the client lane builds once your M4 T5
  tells the winner's owner the adventure's capture list (HER-ART-004); CLT-Q4, the battlefield
  picture's variants 0 and 1, read from the wire since T3b1, recorded once one of your battles
  has trees, mountains or dead vegetation around it; `CLT-STUB-4` (no Auto Combat switch in a
  live game's battle: the computer's choices for the human's side need your state) and
  `CLT-STUB-5` (a hot-seat battle between two of your humans is not played: the seat's side
  alone is human; with your M5). Each is a line in the client queue's inbox: tell the client
  lane when your task reaches it. HD's content is E29 (refined 2026-11-30, `docs/epics/E29-hd-mod.md`:
  split with the client lane by screen, after E24), the modern graphics options E32 (a sketch).

- 2026-11-11 (the town lane, E09 T19c2, branch `town/e09-t19c2`; **for the town screen's
  builds**, when your viewer offers them): construction is in the game (E09 increment 2). The
  owner builds with `GameCommand::Town(TownCommand::Build { town, building })`, one a town a day
  (TWN-BLD-001 to -007; a refusal is a typed `TownCommandError`, the state unchanged). The hall's
  offer for a client is `GameState::town_offer(rules, player, town)`: `TownOffer { possible,
  buildable, payable }` (the hall's never against not now, now, and within the treasury; the
  owner's town only). Each build, the owner's or a town event's, is told as `GameEvent::TownBuilt
  { player, town, building, event }` (`event`: the town event's place in the town's list, `None`
  for the command), then `TownChanged` to each viewer whose view moved (the owner's buildings;
  everyone's day's mark, fort and Capitol; TWN-VEW-004). The town events fire at their owner's
  turn start (`TownEventFired`; day 1's of the first group in
  `GameState::town_events_at_start`). The golden replays `builds-*` on
  `fixtures/maps/e09-builds-36.h3m` play all of it. Nothing to act on before your town screen
  builds.

- 2026-11-10 (the adventure lane, E08 T105b2, branch `adventure/e08-t105b2`; **one new command,
  for the space key**): `h3_adventure::AdventureCommand::Revisit { hero }` visits the entered
  object under the hero again (the original's space key, ADV-TEL-008; no points, no step): offer
  the key where `h3_game::legal_commands` lists the hero's `Revisit` (after the `BuildBoat`s);
  its events are the object's visit's, `NothingToRevisit` its rejection. No new event or view.

- 2026-11-09 (the adventure lane, E08 T105a2, branch `adventure/e08-t105a2`; **one new event,
  for the views**): `h3_adventure::AdventureEventKind` gains `WhirlpoolLoss { hero, slot,
  creature, count }`, told before a Whirlpool's jump to the hero's owner alone: the weakest
  stack's slot and creature and how many it lost (0 for a lone creature kept, when the original's
  ADVEVENT 168 shows too; the whole count for a slot emptied); none for a hero the Sea Captain's
  Hat spares. The jump itself is `HeroTeleported`, the hero in its boat. A boat's step onto a
  Whirlpool's tile is now a visit (it was refused). Nothing to act on before E24 shows a turn's
  moves.

- 2026-11-09 (the adventure lane, E08 T105a1, branch `adventure/e08-t105a1`; **two new events,
  for the views**): `h3_adventure::AdventureEventKind` gains `HeroTeleported { hero, from, to,
  seen_from, seen_to }` (a monolith's or a gate's jump: `HeroStepped`'s fields and projection, a
  viewer told an end only where it sees the hero, so `from` or `to` may be `None`; the two tiles are
  not neighbours: draw it as a jump, not a step) and `LeadsNowhere { hero, object_type, anchor }`
  (a one-way exit or a gate without a pair, the hero's owner's alone: the original's ADVEVENT 70
  for a monolith, 153 for a gate, chosen by the object's kind). The Whirlpool's loss event comes
  with T105a2, the battle at an exit with T105b. Nothing to act on before E24 shows a turn's moves.

- 2026-11-09 (the adventure lane, E08 T104, branch `adventure/e08-t104`; **a refusal, for the
  viewer's map list**): the game's build now refuses a teleporter with a visitable tile off its
  surface (`h3_adventure::SetupError::TeleporterSurface(object index)`, A-42, `ADV-QUIRK-44`): a
  monolith's or a Subterranean Gate's on water or rock, a Whirlpool's on land or rock. None of
  the 160 shipped maps is refused; a crafted map the original may load is. The channels and the
  gates' pairs are the static map's (`StaticMap::channels`), the server's alone: never a view's
  (ADR-0016 point 6). Nothing to act on before the jump's events (T105a).

- 2026-11-07 (the adventure lane, E08 T103a, branch `adventure/e08-t103a`; **the teleporters'
  types, for when E24 draws them**): `h3_adventure::ObjectKind` has three new variants,
  `Monolith { channel: u8, way: MonolithWay }` (`Entrance`, `Exit`, `TwoWay`; the original's classes
  43 to 45, the channel its subclass), `SubterraneanGate` (103) and `Whirlpool { divisor: u32 }`
  (111); the packs' types `base:monolith_{entrance,exit,two_way}_0` to `_2`, `sod:…_3` to `_7`,
  `base:subterranean_gate`, `base:whirlpool` (adventure ruleset part v18). The import maps the
  classes to them in T103b (map import v21); until then they import as blockers. No view changes:
  a viewer sees the type as for any object (ADV-FOG-004); a jump's events come with T105a.

- 2026-11-06 (the town lane, E09 T8c1 and T8c2, `town/e09-t8c1` (#750, merged) and
  `town/e09-t8c2`; **for the map's towns, when E24 draws them**): the observation carries them.
  `h3_adventure::ObjectView::town: Option<TownId>` links a seen object to its town;
  `h3_game::GameObservation::towns: Vec<TownView>` (in `TownId` order: the towns a tile of which
  the viewer has explored; one only on the fringe keeps its object's `town` but has no view)
  holds the hint's and the right-click popup's facts: `owner`, `faction`, `name` (none: the
  client's default, `h3_towns::TownStatic::name`), `fort`, `capitol`, `garrison: GarrisonView
  { level, stacks, army }` (the popup's level 0 to 3; the stacks packed in slot order, the word
  from level 2, the count at 3, as `quick_view_army` 0x530990 places them; `army` by slot to the
  owner's team only) and `owner_facts: Option<TownOwnerView { hall, income }>` at level 3 (the
  owner's team, or a hero of the viewer's with a Rogue whose Visions reach the town's entrance,
  T8c2). What each viewer sees: `docs/06-security.md`, "Towns"; the popup: survey
  `E09-towns.md` §12.3; design note `E09-design.md` §12, §17.

- 2026-11-04 (the adventure lane, E08 T94a, `adventure/e08-t94a`; **your M4 T0 request (2), for the random dwellings**): a random dwelling not tied to a town (216 to 218) resolves when the game is built (the setup stream, before every other draw of the static map): its `ObjectView::object_type` is the drawn dwelling type, its `anchor` the original's moved one (the type's shift: only the Angel Portal's, 1; it may lie one column past the map's right edge, x == width, where only its free cell is) and `blocked`/`visitable` the type's footprint, its `owner` the map's; nothing tells a viewer it was random. One tied to a town stays an untyped blocker until E09 (ADV-STUB-13).

- 2026-11-02 (the battle lane, E26 T5; for a computer side in your battles, when you add one):
  call the fair system actor `h3_battle_ai::choose_fair` by default (ADR-0027 point 4 as
  amended; the user, AI-Q10), the all-seeing `choose` only as a game's option.

- 2026-10-23 (the client lane, E17 M3 T9c, at the split): moved here from the client lane's
  inbox, the adventure lane's entry of 2026-10-21 (E08 T30, decision 65, ADR-0017 point 6 amended
  in #353; for the hot-seat client, E24 M5): **a level-up holds the game.**
  While a hero's level-up with two offers is open, the engine accepts no command but its owner's
  answer (`h3_game::GameState::waiting_for` names the owner; `level_up(owner)`, or the owner's
  `GameObservation.decision` as `DecisionView::LevelUp`, gives the hero, level, primary skill and
  the two offers; `Answer::First`/`Second` answer it). A battle's defender that won answers it
  outside its turn. The user's requirement for hot seat: when the player who must act changes,
  show a handover screen that hides everything (map, hero list, the dialog) until that player
  confirms it is in control, then the level-up dialog alone, and hand back to the player whose
  turn runs the same way, so no one sees another player's view.

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
