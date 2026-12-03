# Client lane — QUEUE

Pre-refined tasks of the client lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E27, the game shell** (refined 2026-11-12, M0, with the user: `docs/epics/E27-game-shell.md`).
M1 to M4 closed (2026-11-13, -17, -19, -21); the shell's own crate and Begin calling play done
2026-12-01. **M5 (in play) refined 2026-12-01** (M5 T0, decisions 79 to 83, CLT-Q174 to
CLT-Q177; T1 cut in three at its start, decision 84; T1a done, T1b done 2026-12-02, decision
86; T1c cut in two, decision 87, T1c1 done 2026-12-02, decision 88; T1c2 done 2026-12-02,
decisions 89, 90; T2 cut in two, decision 91, T2a done 2026-12-02; T2b cut in two, decision 92,
T2b1 done 2026-12-02, decision 93; T2b2 done 2026-12-03 whole, decisions 94, 95; T3 cut in two,
decisions 96, 97, T3a done 2026-12-03): the epic's M5
section has each task's full scope and recipes; the tasks in order. The
original files: stage them from the user's `original-data/` (one large file per staging call; the
user's computer must be online; the HANDOFF's list); never from the installation. The client's
gates: `clients/scripts/check.sh`, the real-asset gate `cargo run -p h3-battle-client -- gate`
from `clients/`; the harness's runbook: `clients/capture/README.md`.

- **M5 T3b, play's end fade and Restart** (decisions 96, 97; §4.3, §4.6, §5.3; CLT-Q97,
  CLT-Q178). **Acceptance:** exact against `opt-restart` (a hot-seat restart recorded, §6.4) and
  the shots after play (`opt-questions`' `main-menu`, `opt-load`'s `menu`, `opt-quit`'s `ending`):
  the fade after every end of play (`screen_fade_out`'s shifts 0, 1, 2 at 50 ms, then black; play's
  last frame to the shell, an additive `h3-sdl` change); the loading screen and its fade,
  each Random town as drawn, a new seed (play's provisional `End::Restart` replaced, its setup
  `HotSeat::restarted`'s, T1a); `CLT-STUB-18` lifted. Found at T3a (design §4.10): the shell's
  replay goes on after play's end already (`Replay::play_ended`); without the fade `opt-questions`'
  `main-menu` is the original's pixels 110 ms early and `opt-load`'s `menu` differs only in its
  arrow's colours (another cursor's DEF after play: the adventure arrow kept, to be checked).
  **Depends on:** nothing. **Status:** ready.
- **M5 T4, Save from play** (§3.6, §4.4; CLT-Q169 (b)). **Acceptance:** exact against
  `scn-save`, `scn-save-none`; the save loads. **Depends on:** T3b. **Status:** waiting (T3b).
- **M5 T5, a loaded game played** (decision 82; CLT-Q160 (a), CLT-Q170 (a); T1a's entry:
  `save::Loaded::for_play`, play's `Game::played`). **Acceptance:**
  exact against `scn-load`'s `load` clip and `map`; `CLT-STUB-13` narrowed to a load whose names
  change the humans. **Depends on:** T4. **Status:** waiting (T4).
- **M5 T6, the end of a scenario after play** (§5.3 to §5.6; decisions 80, 81; play's
  `End::Over` with the result since T1a; the end facts of E10 T4 and T6a in `QUEUE-ARCHIVE.md`,
  2026-12-01). **Acceptance:**
  exact against the after-play parts of `end-conquest`, `end-score-press`, `end-eleventh`,
  `end-week`, `end-lost-week`, `end-lost-skip`; the score `CLT-STUB-16` until E10 increment 2.
  The hot seats' in-play shots (`end-score-press`'s `turn`, `message`) need the map-client
  lane's two fixes (decision 90, its inbox 2026-12-02: Move Hero under the first cover, the
  cover's wait only while its sample plays), then masks as `opt-first`'s `map`'s.
  **Depends on:** T5. **Status:** waiting (T5).
- **M5 T7, M5's closure and E27's.** **Acceptance:** fresh reviewers, M5's review list accepted,
  every recipe played again under Wine, M5 to the archive, the README's and BACKLOG's rows
  (`shared/`). **Depends on:** T6. **Status:** waiting (T6).

## Inbox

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
