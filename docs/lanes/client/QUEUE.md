# Client lane — QUEUE

Pre-refined tasks of the client lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E27, the game shell** (refined 2026-11-12, M0, with the user: `docs/epics/E27-game-shell.md`).
M1 to M4 closed (2026-11-13, -17, -19, -21); the shell's own crate and Begin calling play done
2026-12-01. **M5 (in play) refined 2026-12-01** (M5 T0, decisions 79 to 83, CLT-Q174 to
CLT-Q177): the epic's M5 section has each task's full scope and recipes; the tasks in order. The
original files: stage them from the user's `original-data/` (one large file per staging call; the
user's computer must be online; the HANDOFF's list); never from the installation. The client's
gates: `clients/scripts/check.sh`, the real-asset gate `cargo run -p h3-battle-client -- gate`
from `clients/`; the harness's runbook: `clients/capture/README.md`.

- **M5 T1, play's hooks and the shell's replay into play** (decisions 79, 80, 82). **Scope:**
  play's API (`h3_map_client::play`, `cross-lane` in `h3-map-client` with the user's consent,
  label `cross-lane`): the shell's trait handing play its dialogs as elements hosted over the
  running map (the system options, Save's scenario screen), the settings in and their changes
  out, an `End` for a scenario's end with its result (after play's boxes, the map client's), the
  Random towns as drawn (for T3's restart), an entry for a loaded game (`save::Loaded`, the
  humans as saved); the shell's recipes replayed on into play's headless loop at the recipe's
  clock so that `h3shell.py drawn` lists the in-play shots; the comparisons measured (whole
  frames where play's map is the original's, a recorded mask per shot elsewhere). **Acceptance:**
  the API tested headless; `drawn` lists the `options` group's `map` and dialog shots, as recorded
  or masked with each mask recorded; the inboxes' entries for E27 M5 (the end facts of E10 T4,
  the hand-over of E10 T6a, the map-client lane's T6c and T6d notes) read and placed; the map-client lane told.
  **Depends on:** nothing. **Status:** ready (its cut offered at its start, decision 83: the API
  first and the replay into play second, or whole).
- **M5 T2, the system options dialog** (§4.1, §4.2, §4.5, §4.7; CLT-Q102). **Acceptance:** exact
  against `opt-first`, `opt-rows`, `opt-bars`; the settings in `settings.toml`, handed to play.
  **Depends on:** T1. **Status:** waiting (T1).
- **M5 T3, the dialog's ends and Restart** (§4.2, §4.3, §4.6; CLT-Q97, CLT-Q98). **Acceptance:**
  exact against `opt-questions`, `opt-load`, `opt-restart`, `opt-quit`; play's provisional
  `End::Restart` replaced. **Depends on:** T2. **Status:** waiting (T2).
- **M5 T4, Save from play** (§3.6, §4.4; CLT-Q169 (b)). **Acceptance:** exact against
  `scn-save`, `scn-save-none`; the save loads. **Depends on:** T3. **Status:** waiting (T3).
- **M5 T5, a loaded game played** (decision 82; CLT-Q160 (a), CLT-Q170 (a)). **Acceptance:**
  exact against `scn-load`'s `load` clip and `map`; `CLT-STUB-13` narrowed to a load whose names
  change the humans. **Depends on:** T4 (and T1's entry). **Status:** waiting (T4).
- **M5 T6, the end of a scenario after play** (§5.3 to §5.6; decisions 80, 81). **Acceptance:**
  exact against the after-play parts of `end-conquest`, `end-score-press`, `end-eleventh`,
  `end-week`, `end-lost-week`, `end-lost-skip`; the score `CLT-STUB-16` until E10 increment 2.
  **Depends on:** T5. **Status:** waiting (T5).
- **M5 T7, M5's closure and E27's.** **Acceptance:** fresh reviewers, M5's review list accepted,
  every recipe played again under Wine, M5 to the archive, the README's and BACKLOG's rows
  (`shared/`). **Depends on:** T6. **Status:** waiting (T6).

## Inbox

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
