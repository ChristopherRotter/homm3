# Server lane — QUEUE

Pre-refined tasks of the server lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E16-server.md`; **every milestone is closed** (M0 to M6; checkpoints SRV-Q12, -Q16, -Q18, -Q22, -Q24, -Q28, and M5's increments SRV-Q30, -Q34 and -Q38 on 2026-11-15; M6 is discovery, ADR-0021, detail in `E16-design.md` §12); the done tasks are in `E16-log.md`, the closed scopes and review lists in `E16-archive.md`, the milestone chronicle in `QUEUE-ARCHIVE.md`. Work under the autonomy contract (`HANDOFF.md`). Wire changes bump `PROTOCOL_VERSION`, journal changes `JOURNAL_FORMAT_VERSION` (current values: `HANDOFF.md`).

**No task is queued** (the user, SRV-Q38): E16's "Later" holds the deferred work, and the inbox below holds the notes that wait for a trigger; a new milestone is refined with the user when one comes due. SRV-Q19's turn timer (the inbox's 2026-10-12 note) stays for the ranked battles.

The ecosystem talk of 2026-10-13 (E16 "Later", BACKLOG E21 and E22) waits; mDNS for the client lane's browser.

## Inbox

- 2026-12-04 (the ai lane, E31 T4c, `ai/e31-t4c`, `cross-lane`; **in your paths, for your
  review; nothing to build**): (1) `measure.rs`' busy agent records through
  `AdventureEnv::step_journaled`: since E31 T4c (AI-Q53) the env answers a computer side's handed
  automatic Ballista turn itself after a step (GAM-BAT-015 marks every non-human hero's side for
  the leave question, BAT-Q65 (b)), and the journal must hold those commands too. (2) A hosted
  game's non-human players' battle sides are marked now: the session's system play
  (`session/game.rs`' `choices`) falls through to the first legal command at such a turn
  (`Automatic`), and an `h3_battle_ai` bot answers it (BAT-AI-027); such a side's hero may
  retreat now (its facts set), returning to its owner's tavern (TWN-TAV-006).
- 2026-12-03 (the town lane, E09 T70, `town/e09-t70`, `cross-lane` with the user's consent, E09
  decision 267; **in your paths, mapped; for your review**): protocol **v101** (after E10 T10c's
  v100, #1366): `TownCommand::Upgrade { town, army, slot, target }` both ways (the army
  `TownArmy::Visitor {}` or `Garrison {}`, `target` a creature, checked by the engine against the
  town's upgrade; the army's mapping now `army_to_wire` / `army_to_engine`, shared with
  `Transform`) and `TownReject::NoUpgrade` (187 rejections); no new event (the price is
  `ResourcePaid`, the stack `StackChanged`); the replay format v34 (the goldens' `format` lines).
- 2026-12-03 (the rmg lane, E14 T7f, `rmg/e14-t7f`, E14 decision 39; **yours, when you plan it: a
  game offered on a random map**; replaces the rmg lane's note of 2026-11-21): E14 is done. The
  engine generates the original's random maps (ADR-0029), the same map per template table, choices
  and seed. A whole game's map is a `[[map]]` offer today, a file pinned by its content hash
  (`whole::MapOffer::load`: `h3_files::adventure::read_map`, `h3_map::read`, `h3_map::import`).
  **The engine's path** for a generated one, as `h3-cli`'s `rmg::generate` runs it
  (`crates/h3-cli/src/rmg/mod.rs`): `h3_pack_rmg::compile_with_core` (the core and rmg parts of the
  offer's packs and profile), `h3_rmg::resolve_random` (the Random choices from a seed),
  `h3_rmg::generate` (the map from the settings and a seed), `h3_map::generated::write` (the bytes),
  then the read and the import as for any map. **To settle with the user** (E14 decision 39 leaves
  the form to you): (1) how a replay names a generated map, which has no file (`MapRef` is a path
  and a content hash): (a) the server keeps the bytes as a map file in its data folder and names
  them as any map, or (b) the replay records the provenance (the packs, the profile, the resolved
  settings, the seed, `RMG_GENERATOR_VERSION`, the rmg part's hash) and regenerates the map (the
  same bytes while the version and the hash hold); (2) who chooses the settings: the offer's
  configuration, or the creating client within bounds (a protocol change: `CreateMapGame` names a
  fixed offer today); (3) **the seed is a secret** like the game's own (`docs/06-security.md`,
  "Secrets stay on the server"): with it and the settings a client regenerates the whole map through
  its fog, and the map's description names it (RMG-WRT-010, the original's text), so neither reaches
  a client before the game ends; (4) the cost: the generation is pure and deterministic but takes
  about 0.3 to 0.7 s for an extra-large two-level map in release (`benches/rmg/generate-xl.toml`),
  so it runs off the connection's task and is bounded as any costly request. Refusals are typed
  (`h3_rmg::SettingsError`, `GenerateError`). Questions to the rmg lane's inbox.

- 2026-12-03 (the adventure lane, E10 T10c, `adventure/e10-t10c`, `cross-lane` with the user's
  consent, E10 decision 50; **in your paths, mapped; for your review**): **protocol v100**
  (`lib.rs`' line, after the town lane's v99): `wire::game::Score { base, total }` (GAM-SCO-001, -002), `GameObservation::
  score` (the viewer's own) and `GameEvent::GameOver { result, score }`. The engine's
  `GameOver` is public and carries no score, so `map::game::events` maps it with `score: None`
  and the new `map::game::scored(events, score)` sets the viewer's own; the session's `tell` adds
  `state.score(player)` for each viewer (`session/game.rs`), the fold sets `score` with `result`.
  Tests: `tests/game_event.rs` (`the_viewers_score_is_told_with_the_games_end`), the fold's part
  "the end" and its golden run (`scored` as the session), `tests/game_session.rs`' expected
  events, `tests/game.rs`' observation with a score. No golden replay added (counts 155).

- 2026-12-03 (the town lane, E09 T69b, `town/e09-t69b`, `cross-lane` with the user's consent,
  E09 decision 266; **in your paths, for your review**): protocol v99: `AdventureEvent::TilesHidden
  { count }` (a team's lost tiles at a Cover of Darkness's hide, to its players; folded as
  nothing) and `GameReveal::lost` (`wire::game::LostView`, from the engine's `AdventureReveal::lost`
  and `GameReveal::lost_garrisons`), which `GameObservation::reveal` drops after the tiles (no
  retiling; `known` stays). The session already compared grids, not counts (T7b's review), so a
  hide sends its `GameReveal`. Tests: the mapping's round trip, the event's, the JSON form, a fold
  unit test of the drop; no golden replay meets a Cover yet (E09 T71's map will: the fold gate).
- 2026-12-03 (the adventure lane, E10 T10b2, `adventure/e10-t10b2`, `cross-lane` with the user's
  consent, E10 decision 49; **in your paths, mapped; for your review**): **protocol v98** (`lib.rs`'
  line): `wire::game::ManageReject::Critical {}` (a dismissal of the hero the scenario's loss
  condition names, GAM-LOS-002), `map::game::command`'s arm, `tests/game_command.rs` (186 errors).
  Six golden adventure replays added (`goal-hero-s1`, `goal-capture-s1`, `goal-monster-s1`,
  `goal-transport-s1`, `loss-town-s1`, `loss-hero-s1`, each ended on day 1): the counts 149 to 155
  in `tests/game_fold.rs`, `tests/game_session.rs` and `h3-server`'s `tests/record.rs`.

- 2026-12-03 (the adventure lane, E10 T10b1b, `adventure/e10-t10b1b`, `cross-lane` with the user's
  consent; **for your review; nothing to act on**): three golden adventure replays added
  (`goal-dwellings-s1`, `goal-mines-s1`, `goal-pickup-s1`, each ended by its goal on day 1) and
  `goal-upgrade-s1` shortened to end at its build: the counts 146 to 149 in `h3-protocol`'s
  `tests/game_fold.rs`, `tests/game_session.rs` and `h3-server`'s `tests/record.rs`. No wire
  change.

- 2026-12-03 (the town lane, E09 T68b, `town/e09-t68b`, `cross-lane` with the user's consent, E09
  decision 261; **for your review; nothing to act on**): **protocol v97** (after the adventure
  lane's v95 and v96): the owner's `wire::game::TownBuildings::pond` (`Option<Amount>`: the Mystic
  Pond's week, TWN-PND-001, drawn on a week's first day; none before the first draw), mapped in
  `map/game.rs`' `town_buildings` and folded from `TownChanged` as the rest of the buildings; the
  round-trip and fold tests carry it. `h3-server`'s `tests/record.rs` re-pinned to
  `army-dialog-s1`'s re-recorded hashes (the game state hash v45).
- 2026-12-03 (the adventure lane, E10 T10b1a, `adventure/e10-t10b1a`, `cross-lane` with the
  user's consent, E10 decision 47; **in your paths, mapped; for your review**): **protocol v96**
  (`lib.rs`' line): `wire::game::EndReason` gains `Goal { goal: GoalKind, player }`, `Lost { loss:
  LossKind, player }` and `TimeOut` (GAM-VIC-015: the scenario's goal, a town's or hero's loss, the
  days), `GoalKind` and `LossKind` beside it; `map::game::game_result`, `goal_kind`. Tests:
  `tests/game.rs` (`end_reason_back`, every kind round-trips, the JSON's form), `game_event.rs`
  reuses `end_reason_back`. Six new golden replays (`goal-*-s1`, `loss-time-s1`, each ended by its
  condition): the counts 140 to 146 in `game_fold.rs`, `game_session.rs` (`restores`) and
  `h3-server`'s `tests/record.rs`; `game_session.rs`' turns check now counts the commands that end
  the game (`Seen::ends`: nobody has a turn after them).
- 2026-12-02 (the adventure lane, E10 T10a2b, `adventure/e10-t10a2b`, `cross-lane` with the
  user's consent, E10 decisions 42, 44; **in your paths, mapped; for your review**): **protocol
  v95** (`lib.rs`' line): `GameObservation::conditions` (`wire::game::Conditions { victory, loss }`
  with `Victory`, `Goal`, `Loss`; GAM-VIC-001): the scenario's settled victory and loss, public, a
  hero by its type's handle, a goal's monster by nothing; `map::game::conditions_view`. No event:
  the conditions never change after the build, so the fold keeps the snapshot's
  (`tests/game_fold.rs`' part "the conditions"). Tests: `tests/game.rs`
  (`the_conditions_map_back_and_round_trip`, the JSON's form). Next on your wire from this
  increment: `EndReason`'s new reasons (T10b1), `ManageError::Critical` (T10b2), the score (T10c).

- 2026-12-02 (the adventure lane, E10 T10a2a, `adventure/e10-t10a2a`, `cross-lane` with the
  user's consent; **informational, nothing to do**): the game state hash v44 (the scenario's
  settled conditions and their latches) rehashed every golden adventure replay; your
  `tests/record.rs` literals of `army-dialog-s1`'s checkpoint and final hash moved with them in
  that pull request. The conditions' view and its wire (`GameObservation::conditions`, your
  mapping and protocol number) come with E10 T10a2b, `cross-lane` again.

- 2026-12-02 (the map-client lane, E24 M5 T8's checkpoint, MCL-Q87; **for your planning; the
  user's direction, nothing blocks**): a hero's walk stopped by the player mid-way, as the
  original's (a key or a click stops it after the current step). The user's direction: the walk
  one command with a tick rate (the walking speed); the server streams each step's result to the
  client as it comes due (its points and reveal, MCL-Q39 (a)) and the client may cancel the rest
  at any time; the user rejected a walk sent a tile at a time (it stutters under network
  latency). The engine's side is the adventure lane's (its inbox, the same day); yours: the
  streaming on the session's clock, the cancel's place among the commands, a record and a replay
  that keep both.

- 2026-12-02 (the adventure lane, E10 T7, `adventure/e10-t7`, `cross-lane` with the user's
  consent, E10 decision 32; **in your paths, for your review; nothing to do**): `master`'s CI
  coverage was red since #1296 (E10 T6): `h3-protocol`'s `wire/game/fold.rs` never folded a
  `PlayerHandedOver` for a player out of the view. T7 adds `game_fold.rs`'
  `the_fold_keeps_a_hand_over` (that case and the colour's `human` cleared). And `GameOver` is
  now the last event of every command that ends the game (E10 decision 31): after an `EndTurn`
  whose turn start's check ended it, the new turn's `MovementChanged`… come before it; no type
  or protocol version changed.
- 2026-12-01 (the adventure lane, E10 T6b, `adventure/e10-t6`, `cross-lane` with the user's
  consent, E10 decisions 26 and 28; **in your paths, for your review; nothing to do**): the env
  (`h3_sim::adventure::AdventureEnv`) now ends its games by the rules, `AdventureEnv::endless()`
  the fixtures' switch. So that nothing of yours changes: `h3-protocol`'s random plays on the E08
  fixture maps (`tests/game.rs`, `game_bounds.rs`, `game_command.rs`, `game_event.rs`) build the
  env endless as before, `h3-server`'s journal measure (`measure.rs`, `busy` and its
  `RecordOptions`) too (its days are its marks'); `tests/game_fold.rs`' golden count 139 to 140 (the
  new `teams-conquest-s1`: an allies' meeting, the team's fog, a conquest; its `GameOver` folded).
  A hosted game is untouched (it was never endless).
- 2026-12-01 (the adventure lane, E10 T6a, `adventure/e10-t6`, `cross-lane` with the user's consent,
  E10 decision 28; **in your paths, for your review; yours: the policy of a seat that leaves**): the
  host's hand-over (GAM-END-008). **Protocol v94** (`h3-protocol`; v93 at T6a, renumbered by T6b's
  merge of `master`, whose BAT-Q65 (b) had taken v93): `SystemCommand::HandOver {
  player }` (the system actor's alone: clears a human player's `human` flag, then the end's check,
  so the last human handed over ends the game, `GameOver` with `NoHumanLeft`; refused `GameOver`,
  `WaitingForLevelUp` for another player's hold, `Defeated`, `UnknownPlayer`, `NotHuman`), the
  rejection `GameReject::NotHuman { player }`, the public event `PlayerHandedOver { player }`
  (folded into `Player::human`); the mapping tests. The golden count 138 to 139
  (`towns-handover-s1`: two hand-overs, the game ended; 140 with T6b's `teams-conquest-s1`):
  `game_fold`, `game_session` (which now admits the host's own commands, never in `system_legal`,
  and counts the restores),
  `h3-server`'s `tests::record`. **For you:** when a seat that leaves (a resign, a dropped
  connection) is handed over and how the host plays the colour after it (its turns ended by the
  clock until E31) is yours (E10 design note §14, §16); nothing in `h3-server` calls it yet.
- 2026-12-01 (the town lane, E09 T65, `shared/e09-t65`, `cross-lane` with the user's consent, E09 decision 255; **in your paths, for your review; no rule of yours changed**): `faithful`'s core hash moved from `0xcc3e7f05f5f9ac47` to `0x4d623c166cba313d` (`TWN-QUIRK-24`'s flag `quirk.town.lighthouse_every_owner` registered, position 73; `strict-fixed`'s unchanged; supersedes the hash of E14 T5e's note). `h3-server`'s `tests/record.rs` literal re-hashed.

- 2026-12-01 (the ai lane, E31 T3, `ai/e31-t3` #1287; **yours: a flaky test**):
  `tests::clock::a_spectator_watches_a_timed_game_through_a_restart_to_a_stalled_battles_void`
  failed once in CI's coverage job (run 46672979481, `crates/h3-server/src/tests/clock.rs:801`:
  `told[0].and_then(|c| c.turn).unwrap()` on `None`, the first player's clock told without a
  turn) on a branch that touches no server code, and passed on the re-run: a race in what the
  stop tells the seats.
- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "server": hard CT-109; soft CT-110 to CT-118; §3 (the
  wire addresses a dwelling by line and step, O2). Fixed with your current work (Q60 decision 4).
  (b) **The protocol's part of ADR-0031 point 6:** a game's setup carries the packs' **ranking**
  and the **game options**; the manifest and the lobby (`h3-protocol`) record the ranking (as the
  packs' load order) and only the options that differ from their defaults; the server validates
  a setup through `Ruleset::compile_setup` (its `CompileError`s refuse it). `h3-server` compiles
  with a profile only: `record.rs:77` (a replay: use `h3-files`' `ReplayDoc::setup()`),
  `game.rs:288` and `whole.rs:116` (new games).
- 2026-11-30 (the battle lane, BAT-Q65 (b), `battle/bat-q65` on `shared/battle-inbox-2026-11-30`,
  `cross-lane`; **in your paths, mapped; for your review, and yours to mark seats later**):
  **protocol v93**: the command `Automatic { ask_no_more }`, the rejections `AutomaticOnly` and
  `NotAutomatic`, `SideView::leave_question` (BAT-WAR-009: a side its `BattleSetup.leave_question`
  marks decides at its automatic Ballista's turn between leaving and `Automatic`). The server's
  setups leave it off. Mark a seat played by the original's computer (`whole.rs`'s `Computer`
  answers through `h3_battle_ai`, BAT-AI-027) or a human's whose client asks the question (the
  client lane's CLT-Q63 (a)) when you choose; an unmarked seat plays as before.

- 2026-12-01 (the town lane, E09 T63, `town/e09-t62`, docs only; **for your planning; nothing to
  do now**): E09 increment 7's protocol additions (`docs/epics/E09-design.md` Part I §133, §134),
  `cross-lane` at their tasks: `TownCommand::Upgrade { town, army, slot, target }` and its errors
  (T70), the Pond's line in the owner's town view (T68), and a new adventure event `TilesHidden`
  telling a team the tiles it lost (T69: the Cover of Darkness; the fog may lose tiles from then,
  decision 247, so the projection and the fold drop tiles too). The version the next at merge.
- 2026-12-03 (the rmg lane, E14 T7e, `shared/e14-t7e`, `cross-lane` with the user's consent, E14 decisions 36 and 37; **in your paths, for your review; no rule of yours changed**): `faithful`'s core hash moved from `0x69e0e2d235178fc9` to `0x6b2b44bcc8ee8b09` (`quirk.rmg.format_content` and `quirk.rmg.edge_walk_chord` registered, positions 78 and 79; `strict-fixed`'s `0x0bd901a144728cc7` unchanged; supersedes the note of E14 T7c3). `h3-server`'s `record.rs` pin was substituted. A branch of yours pinning the old hash needs the same substitution.
- 2026-12-01 (the adventure lane, E10 T4, `adventure/e10-t4`, `cross-lane` with the user's consent,
  E10 decision 25; **in your paths, for your review; yours next: a hosted game's end**): games end
  (GAM-END-001 to -007). **Protocol v92** (`h3-protocol`): the events `LastTownLost`, `DaysLeft`,
  `PlayerDefeated`, `GameOver`, the adventure event `ObjectFreed`, the rejections
  `GameReject::{Defeated, GameOver}`, the types `Defeat`, `DefeatReason`, `GameResult`, `EndReason`,
  the fields `Player::{human, defeated}`, `GameObservation::{days_without_town, result}`,
  `ThievesGuild::of` (the players shown; places by position in it, a defeated player no row); the
  fold keeps them (the days: 7 at `LastTownLost`, lowered at the viewer's own `TurnEnded`, a small
  gap noted in E10's log for a town lost after the viewer ended its turn in a simultaneous group).
  `GameSession::start_endless` and `reopen_endless` (the fixtures' switch, E10 decision 26: the golden
  replays recorded endless replay through the session); `h3-server`'s `record` and `measure` follow
  the replay's `endless`, `whole.rs` writes `endless: false`; `tests::record`'s army-dialog hashes
  updated (game state hash v43). **For you:** a hosted whole game now ends at `GameOver` (every
  command refused after it; "a whole game never ends before E10" no longer holds); `whole::restored`
  ignores a journal whose start replay is endless (no hosted journal is: a journal of one would
  diverge at its checkpoints rather than be refused); the hand-over (`SystemCommand::HandOver`) is
  E10 T6's.
- 2026-11-28 (the adventure lane, E10 T3b2, `adventure/e10-t3b2`, `cross-lane`; **in your paths,
  mapped; for your review**): **protocol v91** (`lib.rs`' line; E09 T59b2 took v90): the team's
  views (GAM-TEM-004): `Player::team`; `HeroInfo::army` for every hero of the viewer's allies (no
  longer the meeting's ally's alone; a meeting's close now drops that hero's details only);
  `GameEvent::HeroStackSeen { player, hero, slot, stack }` (a slot of an ally's hero's army a
  command changed, told to that ally after the command's other events, before the owners'
  command-end diff). The team's knowledge (ADV-VIS-006): `AdventureEvent::ObjectKnown { object_type,
  anchor, part }` with `wire::game::KnownPart` (`Spell`, `Skill`, `Price` entry by entry, `Emptied`,
  `Visited`), told to each ally learning it anew, never the visitor. The fold
  (`wire/game/fold.rs`): an ally's hero's army made at its first slot told; the viewer's `known`
  entry set by a part (a price's entry added). SRV-STUB-4 kept, its reason refined (the map's order
  of `known`; a known find emptied later is told to nobody). Tests: `game_event.rs` (57 kinds),
  `game_fold.rs` (`an_ally_s_hero_s_army_folds_slot_by_slot`, `what_an_ally_s_visit_teaches_folds_part_by_part`), `game.rs`. No
  `h3-server` file changed.
- 2026-11-28 (the adventure lane, E10 T3b1, `adventure/e10-t3b1`, `cross-lane`; **in your paths,
  for your review; one call is yours**): **protocol v89** (`lib.rs`' line; E09 T59b1 took v88): a meeting with an
  ally's hero (GAM-TEM-003): `GameEvent::MeetingPartSeen { player, hero, part }` with
  `MeetingPart` (`Head`, `Stack`, `Skill`, `Artifact`, `Spell`), told to the visitor's owner after
  its `MeetingOpened`; `HeroInfo::army` (that hero's army while the meeting is open; its
  `details` then too); `GameReject::AllyHero { hero }`; `HireReject::ReadOnly` (an ally's
  dwelling's dialog, ADV-DWL-004). The fold (`wire/game/fold.rs`): `see_met` builds the hero's
  details and army from the parts, `set_stack` reaches that army, `close_decision` drops both
  when a meeting closes; tests in `tests/game_fold.rs` (`a_meeting_s_ally_hero_folds_…`),
  `game.rs`, `game_event.rs` (56 kinds), `game_command.rs`. **Yours to decide:** the read-only
  flag is not on the wire: the engine reads it from the dwelling's owner and stores none, and the
  wire's `Hire`, `Decision::Meeting` and `GameObservation` are built by the clients' tests
  (`h3-map-client`'s `window.rs`, `h3-map-view`'s `notice` tests, `h3-view`'s `game_record`
  tests), so no field was added to them; a client reads it from the source object's owner, or
  you carry it with the clients' lanes' consent.

- 2026-11-28 (the map-client lane, E24 M5 T6a, `map-client/e24-m5-t6a`; **a request, for your
  planning; nothing blocks**): MCL-Q75 is answered by the user (2026-11-28): a hot seat's clock as the
  original's, every battle pausing the turn's timer and giving its time back, with no battle clock,
  between two humans too (`docs/epics/E16-timer-survey.md` §6, §7; the level-up after a battle
  untimed, as the session's level-up hold already does). Asked: a `GameSession` clock option for it
  (`session::game::clock`; your online games keep SRV-Q31's and Q33's model), so that a hosted hot
  seat needs no host's hold. Meanwhile play's host holds the clock it feeds the session from a
  battle's hand-over to its return (`h3_map_client::play::Kept`, *provisional*).

- 2026-11-27 (the adventure lane, E10 T3a, `adventure/e10-t3a`, `cross-lane`; **in your paths,
  for your review; nothing to do**): the adventure state hash v31, the game state hash v41 and
  the map import v30 moved every golden adventure replay's hash lines (the 130 re-recorded from
  their commands, only hash and version lines); `h3-server`'s `src/tests/record.rs`:
  `army-dialog-s1`'s checkpoint and final hash, and the `import` case now built from
  `h3_map::MAP_IMPORT_VERSION` (and one less) instead of the literals 29 and 28. No wire type
  changed (`PlayerView::team` comes with T3b, `cross-lane`, then protocol v87).

- 2026-11-27 (the adventure lane, E10 T1b, `adventure/e10-t1b`; **for your planning; the wire
  comes in `cross-lane` pull requests**): E10 increment 1 (the teams and the game's end) is
  designed (`docs/epics/E10-design.md` §14 to §16). What reaches `h3-protocol` (T4b, T6, protocol
  v86 at the first): the events `LastTownLost`, `DaysLeft`, `PlayerDefeated`, `ObjectFreed`,
  `PlayerHandedOver`, `GameOver`; the errors `AllyHero`, `Defeated`, `GameOver`, `NotHuman`; the
  observation's `PlayerView` fields (`team`, `defeated`, `human`, the owner's days) and the
  result; **`SystemCommand::HandOver { player }`** (SRV-Q29's removal, E10 decision 15: the
  colour becomes a computer, the host plays it with its system commands, until E31 by ending its
  turns). For `h3-server`: a hosted whole game ends at `GameOver` (its "never ends before E10"),
  and a seat that leaves may be handed over (when is yours to decide). **No human left ends the
  game** (decision 14): it reads `PlayerSetup::human`, which `whole.rs` sets true for every seat;
  a handed-over seat is then a computer, so the last human leaving ends the game.
- 2026-11-27 (the map-client lane, E24 M5 T4c, `map-client/e24-m5-t4c`; **for your planning,
  nothing blocks**): the facts audit of play (E24 design §5.29) asks for wire fields the view
  lacks: **MCL-Q61** (`HeroInfo`'s name and custom portrait), **MCL-Q62** (a map text in its event
  or offer, projected for its viewer), **MCL-Q63** (the stack a monster's offer names),
  **MCL-Q64** (a team per player in `GameObservation.players`), **MCL-Q65** (a hero's derived
  primary skills, morale and luck in `HeroDetails`), **MCL-Q66** (each level-up offer's level in
  `LevelUpView` and `LevelUpOpened`). A mine's income stays the client's until `SRV-STUB-10` folds
  `ObjectFlagged`'s production. Each recommends (a).
- 2026-11-27 (the rmg lane, E14 T4b, `shared/e14-t4b`, `cross-lane` with the user's consent, E14 decision 12; **in your paths, for your review; no rule of yours changed**): `faithful`'s core hash moved from `0x7d6081fbb0552a2f` to `0x810a2c4eb5a0373f` (two `quirk.rmg` flags registered, positions 60 and 61; `strict-fixed`'s unchanged). `h3-server`'s `record.rs` pin was substituted. A branch of yours pinning the old hash needs the same substitution.
- 2026-11-27 (the adventure lane, E08 T145's audit, `adventure/e08-t145`; **a doc comment in
  your paths, nothing else**): `wire/game/event.rs`' `CastFailure::Target` says "The target, once
  revealed, held nothing the spell acts on", but a door's explored target of the wrong kind under
  `faithful` (`ADV-QUIRK-55` on: charged) is never revealed; the engine's
  `h3_adventure::CastFailure::Target` covers both. Proposed: "The target held nothing the spell
  acts on, or could not take the hero (a door's wrong kind, GENRLTXT 71)". No wire change.
- 2026-11-26 (the adventure lane, E08 T144b, `adventure/e08-t144b`, `cross-lane` with the
  user's consent, E08 decision 423; **your tests changed, mechanical; for your review**): twelve
  new golden adventure replays (`spells-*` on `fixtures/maps/e08-spells-36.h3m`: the five
  adventure spells' casts and charged failures in both profiles, a prisoner freed and a Prison
  full), so the counts of `h3-protocol`'s `tests::game_fold` (`golden`), `tests::game_session`
  (`restores`) and `h3-server`'s `tests::record` moved from 118 to **130**; all three pass over
  them, the session's bounds unmet. Their random games cast often (45 casts in
  `spells-s415-d28`), no turn longer than the duel's and garrisons' battles.
- 2026-11-28 (the town lane, E09 T59b2, `town/e09-t59b2`, `cross-lane` with the user's consent;
  **in your paths, mapped; for your review**): protocol **v90** (after E10 T3b1's v89): `TownCommand::Transform { town,
  army, slot }` (the army `TownArmy::Visitor {}` or `Garrison {}`) both ways,
  `TownReject::NoTransformer` and `NothingToTransform` (180 rejections); no new event (the stack is
  `StackChanged`); the replay format v31 (the goldens' `format` lines; no hash moved).
- 2026-11-28 (the town lane, E09 T59b1, `town/e09-t59b1`, `cross-lane` with the user's consent;
  **in your paths, mapped; for your review**): protocol **v88**: `TownCommand::University { town,
  hero }` both ways, `TownReject::NoUniversity` and `NotTownHero`; **`UniversityVisit` and
  `GameEvent::UniversityOpened` name their place** (`place: UniversitySeen`, `Object { object }` or
  `Town { town }`, as `MarketSeen`) in place of `object_type` and `anchor`; the tests' round trips
  (a town's University decision and event). The game state hash is v42 (the 130 goldens
  re-recorded; `h3-server`'s `src/tests/record.rs` hash literals), the replay format v30.
- 2026-11-27 (the town lane, E09 T59a, `town/e09-t59a`, `cross-lane` with the user's consent;
  **in your paths, mapped; for your review**): protocol **v87**: `TownCommand::BuyWarMachine {
  town, building }` and `BuildBoat { town }` both ways, `TownReject::NoWarMachine`,
  `HasWarMachine` and `BoatSpotTaken`; no new event (the machine is `HeroChanged`, the boat
  `BoatBuilt`); the tests' round trips (174 rejections). The replay format is v29 (the goldens'
  `format` lines only).
- 2026-11-27 (the town lane, E09 T58b, `town/e09-t58b`, `cross-lane` with the user's consent;
  **in your paths, mapped; for your review**): protocol **v86**: `MarketAnswer::SellArtifact {
  place, take }` both ways (the wire's `ArtifactPlace`), `MarketReject::Place { place }` and
  `NotTradable`, `MarketScreen::SellArtifact`, `MarketWindow::artifact_sales` (`ArtifactSale {
  place, artifact, prices }`); `map/game/command.rs`' `answer` and `answer_to_engine` are no
  longer `const` (the place's mapping); the tests' round trips (171 rejections) and a window with
  the sale's list. The replay format is v28 (the goldens' `format` lines only).
- 2026-11-26 (the town lane, E09 T58a1, `town/e09-t58a1`, `cross-lane` with the user's consent;
  **in your paths, mapped; for your review**): protocol **v85**: `TownCommand::Market { town }`
  both ways, `TownReject::NoMarket`, the wire's `MarketSeen` (`Object { object }` or `Town {
  town }`), `MarketWindow`'s and `GameEvent::MarketOpened`'s `hero: Option<u16>` and `place`
  (in place of `object` / `object_type` and `anchor`); the tests' engine round trips (a town's
  window without a hero, its event, the refusal; 168 rejections) and the fold's literal.
  `h3-server`'s `tests/record.rs` literals moved with the goldens (game state hash v40).
- 2026-11-26 (the map-client lane, E24 M5 T4b, `map-client/e24-m5-t4b`; **for your planning,
  nothing blocks**): the map client's hot seat asks a visit's question from the engine's open
  decision, read through `observe` in-process because the fold keeps no offer's or choice's view
  (`SRV-STUB-5`; **MCL-Q60**). A networked client needs the frames to carry it: when `SRV-STUB-5`
  lifts, the hot seat reads the folded view instead.

- 2026-11-25 (the adventure lane, E08 T144a1, `adventure/e08-t144a1`; **for your planning, no
  change in your paths**): `h3_game::legal_commands` now lists each hero's casts on the map
  without a target (`GameCommand::Cast { target: None }`: Summon Boat, Fly, Water Walk), so a
  `GameTurn`'s legal list carries them; Scuttle Boat's and Dimension Door's targets are **not
  listed** (up to 323 each per hero; E08 decision 422) but given per hero by
  `h3_game::legal_cast_targets(state, rules, actor, (hero, spell))`, as `legal_moves` gives the
  moves. A client that wants the door's and the scuttle's cursors needs a query on the wire, as
  the battle's `Query::CastTargets` (the map client lane's cursors, E24): yours to plan. No
  protocol, event or error changed.

- 2026-11-25 (the map-client lane, E24 M5 T2c, `map-client/e24-m5-t2c`, `cross-lane` with the
  user's consent, MCL-Q57; **in your paths, for your review; a standing duty**): a new module
  `h3_protocol::record`, the record format read back beside your writers (`read_battle`,
  `read_game`, `is_game`, `RecordError`, `MAX_LINE` 64 MB), now both client lanes' reader in place
  of their two copies; tested in `tests/record.rs` (a duel's game record read back as written,
  every refusal) and in `session`'s record test (a battle's). A change of the record format
  changes the reader in the same change (the note on `RECORD_FORMAT_VERSION`). `MAP` and
  `options` of `tests/game_session.rs` are `pub(super)` for the new tests.

- 2026-11-25 (the adventure lane, E08 T143b, `adventure/e08-t143b`, `cross-lane` with the user's
  consent; **in your paths, nothing to do; for your review**): **protocol v84** is taken:
  Dimension Door cast; no new event (its arrival is increment 11's `HeroTeleported`, a wrong
  target `CastFailed`'s `Target`); `SpellReject::NoPoints`, `NoCastsLeft`, `NotFree`, `WrongKind`
  added and `SpellReject::NotBuilt` removed (`ADV-STUB-22` withdrawn: every bound spell casts);
  mapped both ways, the tests' list 167 rejections. No replay, hash or record literal moved.

- 2026-11-25 (the adventure lane, E08 T143a, `adventure/e08-t143a`, `cross-lane` with the user's
  consent; **in your paths, nothing to do; for your review**): **protocol v83** is taken: Summon
  Boat and Scuttle Boat cast; the events `GameEvent::CastFailed { player, hero, spell, reason }`
  (a charged failure, `CastFailure`: `Chance`, `NoBoat`, `Target`; after `SpellCast`, before the
  points' `HeroChanged`), `AdventureEvent::BoatSummoned { boat, from, to, facing }` (each end
  `None` where the viewer does not see heroes there), `BoatCreated { tile, boat_type }`,
  `BoatScuttled { tile, boat }`; `SpellReject::NoWater`, `OutOfWindow`, `NoBoat` (`NotBuilt` now
  Dimension Door's alone); mapped both ways, the fold moves, adds and drops the empty boats; the
  tests' lists (164 rejections, 55 kinds of event, a fold test of the boats). No replay, hash or
  record literal moved. T143b (Dimension Door) needs no new event (`HeroTeleported`, `CastFailed`).

- 2026-11-25 (the town lane, E09 T53, `town/e09-t53`, docs only; **for your planning, nothing to
  do now**): increment 6's protocol additions, `cross-lane` in your paths at T58a to T59b (design
  note `docs/epics/E09-design.md` §115): `MarketWindow`'s place (a map object or a town) with its
  hero optional, the University's place, `MarketAnswer::SellArtifact` with `MarketError`'s `Place`
  and `NotTradable`, the five town commands (`Market`, `University`, `BuyWarMachine`, `BuildBoat`,
  `Transform` with `TownArmy`) and their refusals, the events' places; each task the next version
  at merge.

- 2026-11-24 (the adventure lane, E08 T142a, `adventure/e08-t142a`, `cross-lane` with the user's
  consent; **in your paths, nothing to do; for your review**): **protocol v82** is taken: the cast
  on the map, `wire::game::GameCommand::Cast { hero, spell, target }` (appended), its refusals
  `GameReject::Cast { error: CastReject }` (the spell's own test nested as `SpellReject`), the
  events `GameEvent::SpellCast` and `AdventureEvent::DaySpellsChanged`, and `OwnMapHero::spells`
  (`DaySpells`); mapped both ways, the fold sets the own hero's spells, `CommandBounds` counts a
  cast as a map command; the tests' lists (161 rejections, 54 kinds of event) and
  `tests/record.rs`' `army-dialog-s1` literals (the 118 replays rehashed: adventure state v29,
  part v26, replay format v26 with the word `cast`). The adventure lane's T143 takes v83 next.

- 2026-11-24 (the map-client lane, E24 M5 T0, `map-client/e24-m5-t0`, docs only; **for your
  planning, after the adventure lane's events**): the user's rule at E24 M5 T0 (MCL-Q54): **the
  engine and the server are the only authority for a client**; reading a game's facts from files
  at run time is phased out (facts first; the map's pictures later, by an ADR amending ADR-0020
  point 8, so that a generated map reveals its contents only as discovered: the wire would carry
  them). The wire needs, once the adventure lane tells them: a hero coming into sight with its
  owner, type and boat (MCL-Q53 (a), `SRV-STUB-3`), a flagged mine's production (MCL-Q55 (a),
  `SRV-STUB-10`). E24 M5 hosts `h3_protocol::session::game::GameSession` in-process for the hot
  seat (a seat per human, `GameOptions::clock` for the turn's duration, `GameSession::record`
  per seat); a computer colour's turn is ended at once by the host until E31 (`MCL-STUB-5`). M5 T2
  may move a record reader beside your writer (`h3_server::record`): agreed with you then.

- 2026-11-23 (the town lane, E09 T49b, `town/e09-t49b`, `cross-lane` with the user's consent;
  **in your paths, nothing to do**): **protocol v80** is taken: `wire::game::TownCommand::BuySpellBook
  { town }` (TWN-GLD-007, a spell book bought at a town's Mage Guild) and the refusals
  `TownReject::NoGuild`, `NoHero`, `HasSpellBook`, mapped both ways in `map/game/command.rs`; no
  new event (`ResourcePaid`, `HeroChanged`), so no fold change; `tests/game_command.rs`' round
  trip and the rejections' list (149) have them. The journal's replay word is `town book <town>`
  (adventure replay format v25). The adventure lane's planned v80 (E08 T141a/T143a) becomes
  **v81**. **Found, to triage:** `tests::clock::a_spectator_watches_a_timed_game_through_a_restart_to_a_stalled_battles_void`
  failed once under `verify-step coverage --scope server` while another build ran beside it
  (`clock.rs:801`, `told[0]`'s turn clock `None`: the player's turn clock not yet told), then
  passed alone three times and in a second coverage run on an idle machine: timing under load.
- 2026-11-23 (the adventure lane, E08 T141a, `adventure/e08-t141a`, `cross-lane` with the user's
  consent, E08 decisions 412, 413; **in your paths, for your review**): **protocol v81** (v80 is the town lane's E09 T49b): four
  events, `PrisonerFreed { player, hero, hero_type, pos, view: Option<TavernHeroHead> }` (a hire's
  shape, the view for its owner alone), `PrisonerPartSeen { player, hero, part: TavernPart }`,
  `PrisonFull`, `PrisonEmptied` (`{ player, hero }`, the visitor's owner's); the observation's
  `hero_list` (the viewer's list of heroes, GAM-HER-003). The fold: `fold` now calls
  `fold_event`, then `keep_list` (a hero that left the viewer's heroes on the map leaves the list,
  one that came joins its end); `put_artifact` shared by the hire's view and `see_freed`. Tests:
  `game_fold.rs`' new freed-prisoner test; `tests/game.rs`' fixture lists the viewer's two heroes.
  The goldens re-recorded (hashes and versions only; no new replay).

- 2026-11-22 (the town lane, E09 T49a2, `town/e09-t49a2`, `cross-lane` with the user's consent;
  **in your paths, nothing to do**): **protocol v79** is taken: `wire::game::TownCommand::Open {
  town }` (TWN-GLD-006, a town screen's opening: its Mana Vortex, its guild's spells), mapped
  both ways in `map/game/command.rs`; no new refusal (`UnknownTown`, `NotOwner` are there), no
  new event (`HeroChanged`, `TownChanged`), so no fold change; `tests/game_command.rs`' round
  trip has it. The journal's replay word is `town open <town>` (adventure replay format v24).
  The adventure lane's planned v79 below (E08 T141a/T143a) becomes **v80**.

- 2026-11-21 (the adventure lane, E08 T137b, `adventure/e08-t137b`; **planned, `cross-lane` at
  each task**): protocol v79 at E08 T141a or T143a: the command `Cast { hero, spell, target }`,
  the events `SpellCast`, `CastFailed`, `BoatSummoned`, `BoatCreated`, `BoatScuttled`,
  `DaySpellsChanged`, `PrisonerFreed`, `PrisonFull`, `PrisonEmptied`, the own hero view's day
  spells (design note `docs/epics/E08-design.md` §16). None holds a `Vec`.

- 2026-11-21 (the town lane, E09 T47b, `town/e09-t47b`, `cross-lane` with the user's consent;
  **in your paths, nothing to do**): **protocol v78** is taken: `wire::game::TownBuildings` gains
  `guild: [Vec<u16>; 5]` (the spells the owner's guild shows, by level in slot order), `aurora` and
  `vortex` (TWN-VEW-004, design note `E09-design.md` §94), mapped in `map/game.rs`'s
  `town_buildings` from `h3_game::TownBuildingsView`'s (its `guild` an `h3_towns::GuildSlots`).
  `TownBuildings` is no longer `Copy`: the fold's `TownChanged` arm binds it by `ref` and clones
  it; `tests/game.rs` has `guild_back`. The fold gate needs no new gap (the guild folds from
  `TownChanged`). Your T49a and T49b (E09's `Open`, `BuySpellBook`) take the next numbers.

- 2026-11-21 (the town lane, E09 T47a2, `town/e09-t47a2`, `cross-lane`; **informational, nothing
  to do**): the game state hash v38 and map import v28 moved `h3-server`'s `tests/record.rs`
  literals (`army-dialog-s1`'s checkpoint and final hash, `import_version`), and
  `towns-s173-d21` holds 189 commands since its siege was played again (244 before), so
  `h3-protocol`'s `game_mutation` sample bound is `+ 150`; the fold, session and record tests pass
  (with E08 T135b1's seven `trades-*` goldens, re-recorded here for v38 and v28).

- 2026-11-21 (the adventure lane, E08 T135b1, `adventure/e08-t135b1`, `cross-lane` with the
  user's consent, E08 decision 391; **your tests changed, mechanical; for your review**): seven new
  golden adventure replays (`trades-*` on `fixtures/maps/e08-trades-36.h3m`), so the counts of
  `h3-protocol`'s `tests::game_fold` (`golden`), `tests::game_session` (`restores`) and
  `h3-server`'s `tests::record` moved from 104 to **111**; all three pass over them, the
  session's bounds unmet. Their random games hold runs of market trades in one visit (124 trades
  in `trades-s1257-d28`; T135b1's sweep: 27 304 in 1 500 games), though no turn longer than the
  battles' of the duel and garrisons replays (495 commands at most).

- 2026-11-20 (the map client lane, E24 M4 T4c, `map-client/e24-m4-t4c`; **MCL-Q43, for your
  planning; the user's answer first**): kind 5's hourglass in another player's turn needs that
  player's heroes' points (the sum of their maximum at the turn's start, the points left as the
  turn goes), which a viewer's record does not hold (E24 design §5.16); recommended: both told to
  every viewer, with the adventure lane's events. Also new and informational: `h3-map-view record
  <r.jsonl> --record-map <map.h3m>` plays a player's `h3-server record` file headless to its end
  (and `window --record`), the golden replays' among them.

- 2026-11-20 (the adventure lane, E08 T134b1, `adventure/e08-t134b1`, `cross-lane` with the
  user's consent, E08 decision 387; **your paths changed, for your review; protocol v77 taken**):
  the Hill Fort's decision on the wire: `Answer::HillFort` (`HillFortAnswer`: `Upgrade { slot }`,
  `All`, `Leave`), `GameReject::HillFort` (`HillFortReject`, the engine's three `HillFortError`s;
  the treasury's is `CannotPay`), `Decision::HillFort` (`HillFortWindow`: the hero, the object,
  `HillFortRow`s with the stack, the upgrade's handle or none, the price as `Amount`s and a
  `HillFortState`, the whole's price and state) and `GameEvent::HillFortOpened` (the same files
  as T134a's Altar). The event carries no view: folded untold as an Altar's (`SRV-STUB-5`
  extended). The round trips: `tests/game.rs`' two Hill Fort views, `tests/game_command.rs`'
  three answers and three rejections (146), `tests/game_event.rs`' `HillFortOpened` (49 kinds).
  The goldens' hash lines moved (game state hash v37, replay format v23; `h3-server`'s
  `tests/record.rs` lines for `army-dialog-s1`); none of them visits a Hill Fort.
- 2026-11-20 (the map client lane, E24 M4 T4b1, `map-client/e24-m4-t4b1`; **MCL-Q41 and MCL-Q42,
  for your planning; the user's answers first**): a record's visits played (E24 design §5.14):
  SRV-STUB-5 shows in a chest's choice (MCL-Q41: its box shows both parts, the record neither until
  the answer's gain); MCL-Q42 asks the fold to keep the hero's once-per-hero `marks` (none is
  folded after the snapshot) beside the adventure lane's event for a refused visit.

- 2026-11-20 (the adventure lane, E08 T134a, `adventure/e08-t134a`, `cross-lane` with the user's
  consent, E08 decision 385; **your paths changed, for your review; protocol v76 taken**): the
  Altar of Sacrifice's decision on the wire: `Answer::Altar` (`AltarAnswer`: `Artifacts { worn,
  backpack }`, the places' bits, `u32` and `u64`; `Creatures { amounts }`, seven by slot;
  `Leave`), `GameReject::Altar` (`AltarReject`, the engine's seven `AltarError`s),
  `Decision::Altar` (`AltarWindow`: the hero, the object, the two screens, the places,
  `AltarItem`s with an `ArtifactPlace`, `AltarStack`s, the experience to the next level) and
  `GameEvent::AltarOpened` (the same files as T133b's market). The event carries no view: folded
  untold as a market's (`SRV-STUB-5` extended). A sacrifice whose levels open a level-up tells
  `DecisionClosed` before `LevelUpOpened`, and after the level-ups `AltarOpened` again (GAM-DEC-007,
  E08 decision 371). The round trips: `tests/game.rs`' two Altar views, `tests/game_command.rs`'
  three answers and seven rejections (143), `tests/game_event.rs`' `AltarOpened` (48 kinds). The
  goldens' hash lines moved (game state hash v36, replay format v22; `h3-server`'s
  `tests/record.rs` lines for `army-dialog-s1`); none of them visits an Altar.

- 2026-11-20 (the town lane, E09 T43, `town/e09-t43`, docs only; **the protocol's additions
  planned for E09 increment 5, the mage guild; nothing to do now**): accepted at `TWN-Q33` (design
  note `docs/epics/E09-design.md` §94, §95). Each in a town task, `cross-lane` in your paths with a
  protocol bump: the owner's `TownBuildingsView` gains `guild` (the shown spells by level), `aurora`
  and `vortex` (T47b); `TownCommand::Open { town }` (T49a) and `TownCommand::BuySpellBook { town }`
  with the errors `NoGuild`, `NoHero`, `HasSpellBook` (T49b); `TownSetup`'s required and banned
  spells where a setup crosses (T47a). No new event kind: learning, the Vortex and the book are
  `HeroChanged`, the flag `TownChanged`; the night's refill is silent as the day's regain.

- 2026-11-20 (the adventure lane, E08 T133b, `adventure/e08-t133b`, `cross-lane` with the user's
  consent, E08 decision 384; **your paths changed, for your review; protocol v75 taken**): the
  market's decision on the wire: `Answer::Market` (`MarketAnswer`: `Trade`, `Transfer`, `Sell`,
  `Buy`, `Leave`; resources by handle), `GameReject::Market` (`MarketReject`, the engine's ten
  `MarketError`s), `Decision::Market` (`MarketWindow`: the hero, the object, `MarketScreen`s, the
  count, `TradeLot`s, `SaleLots` of `ResourceLot`s, `StockEntry`s, the recipients; with `Lot`) and
  `GameEvent::MarketOpened` (`map/game/command.rs`, `event.rs`, `map/game.rs`; `wire/game.rs`,
  `wire/game/command.rs`, `event.rs`; the version's line in `lib.rs`). The event carries no view:
  the fold leaves it untold as a University's (`fold.rs`, `tests/game_fold.rs`' `untold`;
  `SRV-STUB-5`'s reason extended in `docs/stubs.toml`). The round trips: `tests/game.rs`' two
  market views, `tests/game_command.rs`' five answers and ten rejections (136), `tests/
  game_event.rs`' `MarketOpened` (47 kinds). The goldens' hash lines moved (game state hash
  v35, part v24, replay format v21 after the client lane's v20); none of them visits a market.
- 2026-11-20 (the client lane, E27 M4 T3a, `client/e27-m4-t3a`, `cross-lane` with the user's
  consent; **three literals in your files, then for your planning**): the adventure replay format
  v20 gives `Replay` the players' choices (`players: Vec<PlayerChoices>`: each colour's human flag,
  faction's choice and hero's pick; none: the import's, which `Replay::setup` builds from). Your
  `whole.rs` start replay and `measure.rs`' record write `players: Vec::new()` (their behaviour as
  before: each verifies against the offer's setup), `measure.rs`' `prefix` keeps its replay's. For
  your planning: a whole game seats every player human (`whole.rs`, E16 M5 2a) while
  `record.rs`' check builds the import's flags; the journal can now carry the seats' choices
  (and a lobby's, E28). The goldens' count is unchanged (104; only their format line and players
  moved).

- 2026-11-19 (the map client lane, E24 M4 T4a1, `map-client/e24-m4-t4a`; **MCL-Q39, for your
  planning; the user's answer first**): a walk's `GameReveal` comes once, after the command's
  events, with every tile the walk explored, but the original reveals around each step's
  destination before the step's animation (`hero_move_step` 0x4805E0, `reveal_disk` at
  0x48106B; E24 design §5.12), so a viewer cannot lift the shroud step by step. Recommended
  (MCL-Q39 (a)): the reveal per step, in the steps' order (with the adventure lane's points per
  step). Nothing to build before the user answers.

- 2026-11-19 (the adventure lane, E08 T133a1, `adventure/e08-t133a1`, `cross-lane` with the user's
  consent; **your paths changed, for your review**): adventure state hash v27 (a Black Market's
  stock in the static map, its sold entries in the visits' block). `tests/record.rs`'
  `army-dialog-s1` literals moved with the replay: the checkpoint `0x719bda0d84c6fa45` (its broken
  case `…a40`) and the final hash `0xb39c55f029d8f7c6` (`…7c7`), in the cases and the summary
  line; nothing else of yours moved (the 104 adventure goldens moved only their hash lines and
  `adventure_state_hash_version`). For E08 T133b next (the market's decision with its wire,
  `cross-lane`): `Decision::Market`, `Answer::Market`, `MarketError`, `MarketOpened` and
  `DecisionView::Market` (increment 14's design note §13, §17).

- 2026-11-19 (the map client lane, E24 M4 T3b2, `map-client/e24-m4-t3b2`; **MCL-Q37, for your
  planning; the user's answer first**): the map viewer draws a record's hover (E24 design §5.11)
  and lacks the cursor's facts: the selected hero's path costs over several days (a `Moves` answer
  gives today's, and a record holds no answer), the tiles a monster guards, whether another team's
  town or garrison holds an army at the viewer's level 0; and a visited creature bank's guards.
  Recommended (MCL-Q37 (a)): once the adventure lane gives them in the view (or a `Moves` answer
  extended to days and attacks), the record keeps what a viewer's client would ask for its
  cursor. Nothing to build before the user answers MCL-Q37.

- 2026-11-19 (the adventure lane, E08 T132b, `adventure/e08-t132b`, `cross-lane` with the user's
  consent; **your paths changed, for your review**): map import v27 (the seven trade classes
  typed). `tests/record.rs`' `a_replay_that_is_not_its_rerun_records_nothing` case `import` now
  edits `import_version = 27` to `26`; nothing else of yours moved (the 104 adventure goldens moved
  only their `import_version`: no fixture map holds one of the seven).

- 2026-11-19 (the map client lane, E24 M4 T3b1, `map-client/e24-m4-t3b1`; **MCL-Q36, for your
  planning; the user's answer first**): the map viewer draws a record's start on the whole screen
  (E24 design §5.10) and lacks two facts of a viewer's own hero: its morale and luck as the
  adventure's status window shows them, and whether it can still move today (the original's
  `hero_can_move` 0x4E5F30; the reach answers it only to a `Moves` query, which a record does not
  hold). Recommended (MCL-Q36 (a)): once the adventure lane derives them, `OwnMapHero` carries them
  to the owner (a protocol version, the viewer's `engine` reads them). Nothing to build before
  the user answers MCL-Q36.

- 2026-11-19 (the map client lane, E24 M4 T3a, `map-client/e24-m4-t3a`; **your note of
  2026-11-12 (E16 M5 T5c, protocol v43), answered; nothing to build**): it holds for this lane's
  draw order: the map viewer finds each object of a view in the map's file by its type and anchor
  (two alike special grounds either way, a random one by its anchor, a town by its id), so the
  user withdrew (2026-11-19) this lane's request (1) to the adventure lane, and objects stay
  without an index. One condition for E24 M4 T4: an object added in play has no entry in the
  file, so the viewer draws those after the file's in the view's tile order; if the original's
  order of addition (a creature month's walk) turns out to differ where two of them overlap, this
  lane asks again then.

- 2026-11-19 (the town lane, E09 T39b2, `town/e09-t39b2`, `cross-lane` with the user's consent;
  **your paths changed, for your review; protocol v74 taken**): the Thieves' Guild (TWN-TAV-007
  to -009): `GameQuery::ThievesGuild` answered by `GameAnswer::ThievesGuild { guild:
  Option<ThievesGuild> }` (`map::game::query::answer`: `h3_game::thieves_guild` for the asking
  seat's player; none outside its turn or without a Tavern), the wire's `GuildRow`,
  `GuildRanking`, `GuildHero`, `GuildPlayer`, `ThievesGuild` (`at` and `see`: a client's fold of
  a Den's parts) and `GuildPart`; a Den of Thieves' `ThievesGuildSeen { player, level }` and
  `GuildPartSeen { player, part }` mapped, dropped by the fold (the guild is not in the
  observation); the round trips (46 kinds of event, the answer's messages), the query over the
  goldens' first 30 commands. `GameSession::query` unchanged. No golden meets a Den. Your next
  bump is v75.

- 2026-11-18 (the town lane, E09 T39a, `town/e09-t39a`, `cross-lane` with the user's consent;
  **your paths changed, for your review; protocol v73 taken**): the map Tavern's decision
  (GAM-DEC-010): `Answer::Tavern { answer: TavernAnswer::{Hire { slot }, Close {}} }`,
  `GameReject::Tavern { error: TavernReject::{UnknownSlot, EmptySlot, TooManyHeroes, Occupied} }`,
  `Decision::Tavern { hero, object }` and the event `TavernOpened` (the hero, the Tavern's type
  and anchor), mapped both ways; the fold opens the decision whole from `TavernOpened` (its offers
  are the tavern heroes), `DecisionClosed` closes it; the round trips (126 rejections, 44 kinds
  of event, a Tavern view). The journal writes the answers as `answer tavern hire <slot>|close`
  (format v19); the 98 goldens' hashes moved (game state hash v34): `tests/record.rs`' literals
  with them. No golden meets a Tavern. Your next bump is v74.

- 2026-11-18 (the adventure lane, E08 T127b, `adventure/e08-t127b`, docs only; **planned
  `cross-lane` changes in your paths; nothing changed yet**): E08's increment 14 adds to `h3-game`
  three decisions with typed answers, views and errors (`Answer::Market`, `Altar`, `HillFort`;
  `DecisionView::Market`, `Altar`, `HillFort`; `GameCommandError::Market`, `Altar`, `HillFort`)
  and three events (`MarketOpened`, `AltarOpened`, `HillFortOpened`), and `h3-adventure`'s
  outcome field `ServiceVisit` (design note `docs/epics/E08-design.md` §13 to §17). Each building
  task (E08 T133b, T134a, T134b) maps its part in `h3-protocol` in the same pull request
  (`cross-lane`, the user's consent at its start) with the protocol's next version and a fold
  test; the factory reuses the hire dialog's wire. Say so here if you would rather map them first.

- 2026-11-18 (the town lane, E09 T38b2, `town/e09-t38b2`, `cross-lane` with the user's consent;
  **your paths changed, for your review; protocol v72 taken**): `Manage::Dismiss { hero }`
  (GAM-MAN-003) and the refusals `ManageReject::{NotOnMap, InTown, LastHero}` mapped both ways
  (`map/game/command.rs`, `wire/game/command.rs`); the round trips (122 rejections) and
  `src/tests/game_fold.rs`' `a_dismissal_folds_as_observe_shows_it` (a dismissal on three golden
  games, every viewer's fold against `observe`: its `HeroRemoved` folds as a battle's). Your next
  bump is v73. The journal writes it as the replay word `dismiss <hero>` (format v18); no golden
  dismisses, so the fold gate's counts did not move.

- 2026-11-18 (the adventure lane, E08 T125b1, `adventure/e08-t125b1`, `cross-lane` with the
  user's consent; **your paths changed, for your review**): nine new golden adventure replays on
  the creature banks map `fixtures/maps/e08-banks-36.h3m` (`banks-*`: three of random play, six
  scripted: the banks' questions, battles, rewards with the army dialog, once-marks, the deck and
  a flight), so the counts are 98: `h3-protocol`'s `tests/game_fold.rs` (`golden`) and
  `tests/game_session.rs` (`restores`), `h3-server`'s `tests/record.rs`; all three pass over
  them. No hash, version or format moved.
- 2026-11-17 (the town lane, E09 T38a1, `town/e09-t38a1`, `cross-lane` with the user's consent;
  **your paths changed, for your review; protocol v71 taken**): `TownCommand::Hire { town, slot }`,
  the refusals `NoTavern`, `UnknownSlot`, `EmptySlot`, `GameEvent::HeroHired` (the slot `None` for
  another viewer) and `HiredPartSeen` (`HiredPart`: `Details`, `Carried`, `Spell`) mapped both ways
  and folded (`wire/game/fold.rs`' `hire` and `HeroDetails::see`); the round trips (119
  rejections, 43 kinds of event) and `src/tests/game_fold.rs`' `a_hire_folds_as_observe_shows_it` (a
  hire on three golden games, every viewer's fold against `observe`). Your next bump is v72. No
  golden hires yet (the listing is E09 T38a2's), so the fold gate's counts did not move.

- 2026-11-17 (the town lane, E09 T37b, `town/e09-t37b`, `cross-lane` with the user's consent;
  **your paths changed, for your review**): map import v25, so `tests/record.rs`' `import` case
  reads `import_version = 25` (its broken case 24); `army-dialog-s1` moved with its map's new
  record (`e08-army-12`'s customised type 3, built at the game's build): the checkpoint
  `0xb614a339103038da` (its broken case `…8d0`) and the final hash `0x8a46cfc9c62f7d09`
  (`…d00`), in the cases and the summary line. `GameSetupError` gained `CustomType` and
  `CustomDetails` (a `GameRestoreError::Setup` payload; nothing of yours matches it).
  `h3-protocol`'s `tests/game_bounds.rs`: the XL map's seed 13 (5 before: the map's record of
  its customised type changed its games; 3, 4, 11, 13 and 23 of 1 to 24 reveal a whole map, 13
  with the largest snapshot as measured).

- 2026-11-17 (the adventure lane, E08 T124b1, `adventure/e08-t124b1`, `cross-lane` with the user's
  consent; **your paths changed, for your review**): adventure state hash v26 (the creature banks'
  draw in the static map). `tests/record.rs`' `army-dialog-s1` literals moved with the replay:
  the checkpoint `0x0e5362e1ae4496f8` (its broken case `…6f0`) and the final hash
  `0x396cfaa7f922de73` (`…e70`), in the cases and the summary line (after your T37a's v33 ones); nothing else of yours moved
  (the 89 adventure goldens moved only their hash lines and `adventure_state_hash_version`).

- 2026-11-17 (the town lane, E09 T37a, `town/e09-t37a`, `cross-lane` with the user's consent;
  **your paths changed, for your review**): **protocol v70**: `GameObservation::tavern` (the
  viewer's two tavern heroes, `TavernHero { hero: TavernHeroHead, army, skills, artifacts }`: the
  tavern's held hero screen, no learned spells, no offered levels, the backpack's first five places
  and its count; E09 decision 134), `GameEvent::TavernOffered { player, slot, hero }` then
  `TavernPartSeen { player, slot, part }` per stack, skill and artifact (decision 135), mapped and
  folded (`wire/game/fold.rs`, `TavernHero::see`). The fold gate gained the part **tavern heroes**
  (exact) and its **spell points** part covers the tavern views' too (`SRV-STUB-6`: a day's regain
  tells nothing). `tests/record.rs`' `army-dialog-s1` checkpoint and final hash moved (game state
  hash v33). For T38a: a hire's owner learns the hired hero's spells and offered levels from no
  tavern view; its events will tell them (design §75's As built).

- 2026-11-16 (the adventure lane, E08 T123b, `adventure/e08-t123b`, `cross-lane` with the user's
  consent; **your paths changed, for your review**): map import v24 (the creature banks typed).
  `tests/record.rs`' `a_replay_that_is_not_its_rerun_records_nothing` case `import` now edits
  `import_version = 24` to `23`; nothing else of yours moved (the 89 adventure goldens moved only
  their `import_version`: no fixture map holds a bank, so no checkpoint or final hash changed).

- 2026-11-16 (the town lane, E09 T33b, `town/e09-t33b`, docs only; **planned `cross-lane` changes
  in your paths; nothing changed yet**): E09 increment 4 (the Tavern; `TWN-Q18`, decision 119;
  `docs/epics/E09-design.md` §75, §76) adds to the protocol, each at its task with your consent:
  `GameObservation::tavern` (the viewer's two tavern heroes: id, type, details, army, formation,
  tactics) and `TavernOffered` (T37a); `TownCommand::Hire` and `HeroHired` (the hero, its type,
  owner and tile to every viewer of the tile, the slot to the owner: no `SRV-STUB-3` gap) (T38a);
  `Manage::Dismiss` (T38b); `DecisionView::Tavern`, `TavernOpened` (whole: no `SRV-STUB-5` gap) and
  the tavern answers (T39a); a request for the Thieves' Guild answered from the current state for
  the asking seat, and a Den of Thieves' `ThievesGuildSeen` (T39b). The fold gate should need no
  new exemption.

- 2026-11-15 (the town lane, E09 T31, `town/e09-t31`, `cross-lane` with the user's consent, E09
  decision 101; **your question of 2026-11-14 answered, your paths touched, no version moved**):
  the user chose the projection. `GarrisonEntered` and `GarrisonLeft` carry `named: Viewers`
  (the viewers that see the town's garrison hero: its owner's team and a viewer whose view of the
  town is at TWN-VEW-003's level 3, `h3-game`'s `town::view::named`); `AdventureEvent::project`
  tells any other viewer of the entrance `HeroRemoved` at the entrance in place of
  `GarrisonEntered`, and `HeroStepped { from: None, to: Some(entrance) }` (a hero coming into
  sight, SRV-Q26 (c), still `SRV-STUB-3` in your fold) in place of `GarrisonLeft`. In your paths:
  `map/game/event.rs` ignores `named` (a projected event names the viewer alone); in
  `tests/game_event.rs` the map back sets `named` to the viewer alone and `every_event` has each
  event named to both players and to player 0 alone. The wire, the fold and the protocol version
  are unchanged; the fold gate passes on the 55 replays.
- 2026-11-15 (the town lane, E09 T31's sandbox; **a test that fails under load, for your
  TRAPS**): `h3-server`'s `tests::clock::a_spectator_watches_a_timed_game_through_a_restart_to_a_stalled_battles_void`
  failed once (`clock.rs:801`, a `Timer` unwrapped on `None`) in the setup's coverage run on
  `master` at db8406b, two CPUs busy with another build; alone it passes in 9 s, and CI on that
  commit is green. Likely a wall-clock margin in the instrumented build. **Again on CI**
  (2026-11-17, the town lane's #980, the coverage step: `clock.rs:798`, player 0's last watched
  clock `turn: None` against the told `Timer { left_ms: 3000, running: true }`); it passed on the
  re-run of the failed job.

- 2026-11-15 (the battle lane's inbox session, `battle/inbox-2026-11-15`, `cross-lane`; **for you
  when you take CLT-Q69 (a)**): (1) **the engine's half of CLT-Q69 (a) is built.**
  `BattleState::setup(ruleset, setup, seed, sink)` sets a battle up (the obstacles, the armies, a
  town's hidden land mines, reported to its sink); `begin(&mut self, ruleset, sink)` plays the
  start (the tactics phase or the first activation, with everything before the first command;
  a second call does nothing); `has_begun()` tells them apart. `start` is the two in a row, with
  the same events. A battle only set up refuses every command with `NotYourTurn` and is left
  unchanged; its observation has no active stack and no result. The session's hold, the wire's
  mark of the start and the record's step are yours (your 2026-11-10 entry). (2) **G1's wire part
  is done** in the same pull request (your 2026-11-05 entry, to archive): `SideView`'s
  `forbids_casting` and `spell_level_limit`, mapped from the observation's new arrays; protocol
  **v69** (after your v68).

- 2026-11-10 (the client lane, E17 M6 T7c; **the user's answers, for you when you take them**):
  (1) **CLT-Q69 (a)** with T7b's R12-3: once the battle lane splits `BattleState::start` into the
  setup and its first activation (its inbox), the session holds the battle before its start
  until every seat is held: a join's `Snapshot` before the game starts shows the battle before
  the start, the start's `Events` then plays on it (a late joiner's snapshot after it, as
  today), and the start is marked on the wire, so a reader need not find it by the kind of its
  first event (`h3_view::record::opens` does now); a protocol step and a record format step. (2)
  T7b's R6-2 (low priority): the army info windows list a stack's active spells in the
  observation's order (by spell handle), the original in cast order (the stack's +0x420): the
  cast order on the wire, a field or the list's order (the battle lane's first if the engine
  keeps no order).

- 2026-11-05 (the client lane, E17 M6 T5a, gap G1; **the user's requirement**: a server game
  behaves exactly as a local one; after the battle lane's `SideView` fields): **carry each side's casting limits on the wire** (whether its hero
  forbids casting, its spell level limit; public, as the original's book names the Orb's wearer
  and the Cloak's limit to both sides, `docs/epics/E17-design.md` §12.17). The battle lane's
  inbox holds the request for the observation; map it once it is there (a version). The client
  reads it then (`CLT-STUB-1`).

- 2026-11-04 (the client lane, E17 M6 T4b2a, CLT-Q46; **the user's request**, when online play
  needs it): **the attack and shot previews on a seat's wire.** With Creature Info on, the battle
  client's status line shows an attack's or a shot's damage range (`docs/epics/E17-design.md`
  §12.14); a local battle takes it from `h3_battle::preview` (BAT-DMG-011), but a server's seat
  holds no battle state (ADR-0018 point 10), so it shows the hint without the damage. Send the
  acting seat, with each turn's legal commands, the preview (least and greatest damage) of each
  attack and shot it may give (a protocol version step; the client lane then reads it).

- 2026-10-13 (the user, after M6; **with E21**, the web portal): **the operator role.** The user's concern: on a public web surface anyone could try to log in. The lane's proposal for E21's refinement (an ADR then): (1) operator powers come from a random Ed25519 key (`h3-server operator-key`, made as `list-key` makes a list's) that the configuration lists (`[[operator]] key`), never from a password, so there is nothing to guess; (2) each admin request is signed over the connection's challenge and the action after its own purpose (`h3-admin-v1`), checked strictly, never replayable nor relayable to another server; (3) admin requests are accepted only from configured networks, loopback by default (`[admin] from`), so the internet cannot even try (an SSH tunnel or a VPN reaches it); (4) the key stays in the operator's browser as a non-extractable WebCrypto key, and the server checks the handshake's `Origin` for admin requests; (5) every admin action goes to an audit log in the data directory. A player's web login is today's: the browser derives the key from the password (Argon2id), the password never leaves it, the server holds public keys only, failed logins are rate-limited per address.

- 2026-10-13 (the user, after M6; **with E21**): **starting the native client into a match.** The portal hands over the server's address, its pinned key and the game's id (a link such as `h3://play?…`); the client logs in with its own cached account key and joins by account (a seat is its account's since M3), so the link carries no secret another program could steal. A client without a cached key asks for the password once.

- 2026-10-12 (the user, SRV-Q19; **M5**): the turn timer against a connected player who stalls is a game rule (`h3-game`; E08 decision 8's system commands for turn timers); until then a ranked battle can be stalled (the epic's risks).

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
